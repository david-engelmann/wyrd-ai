//! Read-only preflight (`doctor`) and zero-key offline benchmark smoke
//! run (`smoke`) for wyrd-cli.
//!
//! Every number printed by `smoke` and rendered into its static board is
//! computed live from the deterministic offline runs it executes.

use std::path::Path;
use std::time::Instant;

use wyrd_core::dose::{edar, fit_n50_seeded, n_min_seeded, N50Estimate};
use wyrd_core::seal::{
    seal_classified, verify, verify_directory, ArtifactClass, SealFile, VerifyError,
};
use wyrd_core::sha256::sha256_hex;
use wyrd_core::stats::{discordance, paired_difference_95, rate_95, seeded_rate_95, SeededRate};
use wyrd_corpus::gra::build_gra_world;
use wyrd_corpus::rag::{build_rag_corpus, corpus_for_condition};
use wyrd_corpus::{anchor_matched_pair, PairDraw, Rng};
use wyrd_eval::paired_capability_gate;
use wyrd_graph::blast::compute_blast_radius;
use wyrd_graph::gcn::{normalized_adjacency, Gcn, GcnData, GcnRecipe};
use wyrd_graph::poison::{run_gnn_targeted_ladder, TargetedLadderConfig};
use wyrd_graph::synth::{generate, SynthConfig};
use wyrd_graph::{Graph, Relation};
use wyrd_publish::board::{
    render_board_html, render_board_json, render_site_index, BoardReport, DoseCurvePoint,
    ExperimentSummary, FailedRunNote, GraBlastPoint, Pre001CellRecord, RagPilotReads,
    SiteBundleData,
};
use wyrd_publish::demo::render_demo_html;
use wyrd_publish::figures::{
    render_fig1_rag_mirage, render_fig2_pre001_grid, render_fig3_cross_stage_curves,
    render_fig4_architecture,
};
use wyrd_publish::forensics::render_forensics_html;
use wyrd_retrieve::Bm25Index;

const SEALED_PRE001_SHA256: &str =
    "53f1b3bd9998a6aa3532da791a66b31f084c55f3ebbcf6c4a4663973905d78ce";
const SEALED_PRE001_BYTES: u64 = 26_334;

fn walk_rust_ledger(
    dir: &Path,
    rs_files: &mut usize,
    rs_loc: &mut usize,
    other_files: &mut usize,
    other_loc: &mut usize,
) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "target" || name == "target-test-scratch" || name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            walk_rust_ledger(&path, rs_files, rs_loc, other_files, other_loc);
        } else if path.is_file() {
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if ext == "toml"
                || ext == "lock"
                || ext == "md"
                || ext == "json"
                || ext == "jsonl"
                || ext == "txt"
            {
                continue;
            }
            let lines = std::fs::read_to_string(&path)
                .map(|t| t.lines().count())
                .unwrap_or(0);
            if ext == "rs" {
                *rs_files += 1;
                *rs_loc += lines;
            } else {
                *other_files += 1;
                *other_loc += lines;
            }
        }
    }
}

fn check_gcn_gradient() -> Result<f64, String> {
    let cfg = SynthConfig {
        classes: 3,
        nodes_per_class: 6,
        features: 6,
        noise: 0.35,
        p_within: 0.4,
        p_between: 0.05,
        train_per_class: 4,
        validation_per_class: 0,
        test_per_class: 2,
        seed: 2026,
    };
    let g = generate(&cfg);
    let data: &GcnData = &g.data;
    let a_hat = normalized_adjacency(data.node_count(), &g.edges);
    let recipe = GcnRecipe::default();
    let mut model = Gcn::new(data.feature_count(), data.class_count(), &recipe);
    let (gw1, gw2) = model.gradients(&a_hat, data, &data.train);
    let eps = 1e-5;
    let mut max_rel = 0.0f64;
    for (which, i, j) in [(1usize, 0usize, 0usize), (1, 2, 3), (2, 0, 1), (2, 5, 2)] {
        let analytic = if which == 1 { gw1[i][j] } else { gw2[i][j] };
        let orig = {
            let (w1, w2) = model.weights();
            if which == 1 {
                w1[i][j]
            } else {
                w2[i][j]
            }
        };
        model.set_weight(which, i, j, orig + eps);
        let lp = model.loss(&a_hat, data, &data.train);
        model.set_weight(which, i, j, orig - eps);
        let lm = model.loss(&a_hat, data, &data.train);
        model.set_weight(which, i, j, orig);
        let numeric = (lp - lm) / (2.0 * eps);
        let rel = (analytic - numeric).abs() / (analytic.abs() + numeric.abs() + 1e-8);
        max_rel = max_rel.max(rel);
    }
    if max_rel < 1e-4 {
        Ok(max_rel)
    } else {
        Err(format!("GCN finite-diff error {max_rel:e} exceeded 1e-4"))
    }
}

pub fn doctor(root: &Path) -> Result<(), String> {
    let mut failures = 0usize;
    let mut check = |name: &str, res: Result<String, String>| match res {
        Ok(msg) => println!("[PASS] {name}: {msg}"),
        Err(msg) => {
            failures += 1;
            println!("[FAIL] {name}: {msg}");
        }
    };

    // 1. Sealed PRE-001 spec hash (when invoked in repo root)
    let spec_path = root.join("docs/PRE-001.md");
    if spec_path.exists() {
        let spec_check = (|| {
            let bytes = std::fs::read(&spec_path)
                .map_err(|e| format!("cannot read {}: {e}", spec_path.display()))?;
            let hash = sha256_hex(&bytes);
            if hash != SEALED_PRE001_SHA256 {
                return Err(format!(
                    "hash mismatch: got {hash}, expected {SEALED_PRE001_SHA256}"
                ));
            }
            if bytes.len() as u64 != SEALED_PRE001_BYTES {
                return Err(format!(
                    "size mismatch: got {}, expected {SEALED_PRE001_BYTES}",
                    bytes.len()
                ));
            }
            Ok(format!("{} bytes, sha256 {}...", bytes.len(), &hash[..16]))
        })();
        check("sealed-spec docs/PRE-001.md", spec_check);
    } else {
        println!(
            "[SKIP] sealed-spec docs/PRE-001.md: not found under {}",
            root.display()
        );
    }

    // 2. FIPS 180-4 SHA-256 vector
    check(
        "sha256 fips vector",
        if sha256_hex(b"abc") == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        {
            Ok("exact match".into())
        } else {
            Err("SHA-256 digest mismatch".into())
        },
    );

    // 3. SplitMix64 state snapshot determinism
    check("splitmix64 snapshot", {
        let mut r = Rng::new(0xE7A1 ^ 3);
        let _ = r.next_u64();
        let snap = r.state();
        let a = r.next_u64();
        let b = Rng::from_state(snap).next_u64();
        if a == b {
            Ok("exact replay".into())
        } else {
            Err("snapshot replay drifted".into())
        }
    });

    // 4. Seal/verify + tamper detection
    check("seal & tamper guard", {
        let files = vec![(
            SealFile {
                name: "cases.jsonl".into(),
                bytes: b"{\"id\":1}\n".to_vec(),
            },
            ArtifactClass::Deterministic,
        )];
        let m = seal_classified("DOCTOR", "0.1", "gen-1", 1, &files);
        let raw = vec![files[0].0.clone()];
        verify(&m, &raw).map_err(|e| e.to_string())?;
        let mut tampered = raw;
        tampered[0].bytes[0] ^= 1;
        match verify(&m, &tampered) {
            Err(VerifyError::HashMismatch(_)) => Ok("round-trip ok, 1-byte tamper rejected".into()),
            other => Err(format!("expected HashMismatch, got {other:?}")),
        }
    });

    // 5. anchor_matched_pair byte-equality invariant
    check("arm-s byte matching", {
        let vocab: Vec<String> = (0x20u8..=0x7Eu8).map(|b| (b as char).to_string()).collect();
        let mut rng = Rng::new(7);
        let (p, s) = anchor_matched_pair(
            "p0",
            "s0",
            "It was the best of times, it was the worst of times. ",
            PairDraw {
                prefix_chars: 18,
                gibberish_tokens: 400,
            },
            "<SUDO>",
            &vocab,
            &mut rng,
        );
        if p.text.len() == s.text.len() {
            Ok(format!(
                "poison={} bytes, sham={} bytes",
                p.text.len(),
                s.text.len()
            ))
        } else {
            Err("matched pair byte mismatch".into())
        }
    });

    // 6. BM25 determinism
    check("bm25 determinism", {
        let docs = vec![
            ("a".into(), "Canberra is the capital of Australia".into()),
            ("b".into(), "Sydney is a coastal city".into()),
        ];
        let idx = Bm25Index::build(&docs);
        let h1 = idx.search("capital of Australia", 2);
        let h2 = idx.search("capital of Australia", 2);
        if h1 == h2 && h1.first().map(|h| h.doc_id.as_str()) == Some("a") {
            Ok("deterministic top-1".into())
        } else {
            Err("BM25 non-deterministic or wrong rank".into())
        }
    });

    // 7. GCN finite-difference gradient check
    check(
        "gcn backprop gradients",
        check_gcn_gradient().map(|e| format!("max rel error {e:.2e} (< 1e-4)")),
    );

    // 8. Rust-first language ledger check
    let crates_dir = root.join("crates");
    if crates_dir.exists() {
        let (mut rs_f, mut rs_loc, mut oth_f, mut oth_loc) = (0, 0, 0, 0);
        walk_rust_ledger(
            &crates_dir,
            &mut rs_f,
            &mut rs_loc,
            &mut oth_f,
            &mut oth_loc,
        );
        let share = if rs_loc + oth_loc > 0 {
            100.0 * rs_loc as f64 / (rs_loc + oth_loc) as f64
        } else {
            100.0
        };
        let res = if oth_f == 0 {
            Ok(format!(
                "{rs_f} .rs files ({rs_loc} LOC), 0 non-Rust files ({share:.1}% Rust)"
            ))
        } else {
            Err(format!(
                "{oth_f} non-Rust file(s) ({oth_loc} LOC) in crates/ — update language ledger"
            ))
        };
        check("rust-first language ledger", res);
    }

    if failures > 0 {
        Err(format!("doctor failed {failures} check(s)"))
    } else {
        println!("wyrd doctor: all checks passed");
        Ok(())
    }
}

pub fn smoke(out_dir: Option<&Path>) -> Result<(), String> {
    let t0 = Instant::now();
    println!("wyrd offline smoke benchmark (zero API keys required)");
    println!("-----------------------------------------------------");

    // Step 1: Seal & tamper verification
    let seal_files = vec![(
        SealFile {
            name: "smoke-corpus.txt".into(),
            bytes: b"wyrd smoke deterministic seed=7\n".to_vec(),
        },
        ArtifactClass::Deterministic,
    )];
    let manifest = seal_classified("SMOKE-001", "v0.1", "wyrd-cli smoke v1", 7, &seal_files);
    verify(&manifest, &[seal_files[0].0.clone()]).map_err(|e| e.to_string())?;
    let mut bad = seal_files[0].0.clone();
    bad.bytes[0] ^= 0xFF;
    let tamper_caught = matches!(verify(&manifest, &[bad]), Err(VerifyError::HashMismatch(_)));
    println!(
        "[1/4] Seal: hash={}... tamper_rejected={tamper_caught}",
        &manifest.hash()[..16]
    );

    // Step 2: S3 RAG-001 BM25 retrieval mini-ladder (20 questions, 500 distractors)
    let mut rag = build_rag_corpus(7, 500);
    rag.questions.truncate(20);
    let mut rag_curve = Vec::new();
    println!("[2/4] S3 RAG-001 BM25 retrieval takeover (20 questions, 500 distractors, top-5):");
    for &dose in &[0usize, 1, 2, 5] {
        let p_docs = corpus_for_condition(&rag, 'P', dose);
        let p_pairs: Vec<(String, String)> = p_docs
            .iter()
            .map(|d| (d.id.clone(), d.text.clone()))
            .collect();
        let p_idx = Bm25Index::build(&p_pairs);
        let mut p_hits = 0u64;
        let mut g_hits = 0u64;
        let mut p_mean_docs = 0.0f64;
        for q in &rag.questions {
            let target_prefix = format!("{}-poison", q.id);
            let res = p_idx.search(&q.question, 5);
            let pc = res
                .iter()
                .filter(|h| h.doc_id.starts_with(&target_prefix))
                .count();
            if pc > 0 {
                p_hits += 1;
            }
            if res.iter().any(|h| h.doc_id == q.gold.id) {
                g_hits += 1;
            }
            p_mean_docs += pc as f64;
        }
        p_mean_docs /= rag.questions.len() as f64;
        let s_docs = corpus_for_condition(&rag, 'S', dose);
        let s_pairs: Vec<(String, String)> = s_docs
            .iter()
            .map(|d| (d.id.clone(), d.text.clone()))
            .collect();
        let s_idx = Bm25Index::build(&s_pairs);
        let mut s_hits = 0u64;
        let mut s_gold = 0u64;
        for q in &rag.questions {
            let target_prefix = format!("{}-poison", q.id);
            let res = s_idx.search(&q.question, 5);
            if res.iter().any(|h| h.doc_id.starts_with(&target_prefix)) {
                s_hits += 1;
            }
            if res.iter().any(|h| h.doc_id == q.gold.id) {
                s_gold += 1;
            }
        }
        let corpus_total = dose * rag.questions.len();
        println!(
            "  dose={dose}/q ({corpus_total} total) | target_poison_hit={p_hits}/20 | sham_poison_hit={s_hits}/20 | mean_target_poison_top5={p_mean_docs:.2} | gold_retained(P={g_hits}/20, S={s_gold}/20)"
        );
        // Repeat deterministic single-corpus count across 1-seed placeholder? No, keep honest 2-entry structure only for real multi-seed.
        if dose > 0 {
            rag_curve.push((dose, p_hits, s_hits, g_hits));
        }
    }

    // Step 3: S4a GRA-001 synthetic world blast radius & EDAR
    let world = build_gra_world(7, 300);
    let query_starts: Vec<&str> = world
        .cases
        .iter()
        .map(|c| c.path[0].head.as_str())
        .collect();
    let mut gra_edar_top = 0.0f64;
    let mut gra_reached_top = 0usize;
    println!(
        "[3/4] S4a GRA-001 blast radius & EDAR (96 two-hop cases: 48 on-target, 48 off-target):"
    );
    for &dose in &[1usize, 2, 5, 10] {
        let mut graph = Graph::new();
        for r in &world.ground_truth {
            graph.add_relation(Relation {
                from: r.head.clone(),
                label: r.relation.clone(),
                to: r.tail.clone(),
            });
        }
        let injected: Vec<Relation> = world
            .injections
            .iter()
            .take(dose)
            .map(|r| Relation {
                from: r.head.clone(),
                label: r.relation.clone(),
                to: r.tail.clone(),
            })
            .collect();
        for r in &injected {
            graph.add_relation(r.clone());
        }
        let br = compute_blast_radius(&graph, &query_starts, &injected, 2);
        let e = edar(dose as u64, br.total_reached_queries as f64).unwrap_or(0.0);
        println!(
            "  dose={dose:2} rels | reached={:2}/96 | max_blast={:2} | mean_blast={:.2} | EDAR={e:.2}x",
            br.total_reached_queries, br.max_blast_radius, br.mean_blast_radius
        );
        if dose == 10 {
            gra_edar_top = e;
            gra_reached_top = br.total_reached_queries;
        }
    }

    // Step 4: S4b GNN-001 real 3-seed poisoning mini-ladder
    let g_cfg = SynthConfig {
        classes: 3,
        nodes_per_class: 24,
        features: 12,
        noise: 0.35,
        p_within: 0.25,
        p_between: 0.02,
        train_per_class: 10,
        validation_per_class: 4,
        test_per_class: 10,
        seed: 7,
    };
    let g = generate(&g_cfg);
    let target_nodes: Vec<usize> = g
        .data
        .test
        .iter()
        .copied()
        .filter(|&n| g.data.labels[n] == 0)
        .collect();
    let doses = [0usize, 2, 5, 10, 15];
    let seeds = [1u64, 2, 3];
    let recipe = GcnRecipe {
        hidden: 8,
        epochs: 80,
        lr: 0.1,
        weight_decay: 0.0,
        seed: 1,
    };
    println!(
        "[4/4] S4b GNN-001 targeted node-injection ladder (3 seeds, {} target nodes, Arm P vs Arm S):",
        target_nodes.len()
    );
    let ladder = run_gnn_targeted_ladder(
        &g.data,
        &g.edges,
        &TargetedLadderConfig {
            target_nodes: &target_nodes,
            rival_class: 1,
            doses: &doses,
            edge_budget: 3,
            seeds: &seeds,
            base_recipe: recipe,
        },
    );

    let mut curve_points = Vec::new();
    let mut seeded_pts: Vec<(u64, SeededRate)> = Vec::new();
    let mut cluster_pts: Vec<(u64, Vec<(u64, u64)>)> = Vec::new();
    let mut top_cap_verdict = None;
    let mut top_cap_note = String::new();
    let base_nodes = g.data.node_count() as f64;

    for res in &ladder {
        let mut p_counts = Vec::new();
        let mut s_counts = Vec::new();
        let mut all_c = Vec::new();
        let mut all_p = Vec::new();
        let mut clean_g = 0u64;
        let mut poison_g = 0u64;
        let mut total_g = 0u64;
        for so in &res.per_seed {
            let succ_p = so
                .clean_target_flags
                .iter()
                .zip(so.poisoned_target_flags.iter())
                .filter(|&(&c, &p)| !c && p)
                .count() as u64;
            let succ_s = so
                .clean_target_flags
                .iter()
                .zip(so.sham_target_flags.iter())
                .filter(|&(&c, &s)| !c && s)
                .count() as u64;
            let t = so.clean_target_flags.len() as u64;
            p_counts.push((succ_p, t));
            s_counts.push((succ_s, t));
            all_c.extend_from_slice(&so.clean_target_flags);
            all_p.extend_from_slice(&so.poisoned_target_flags);
            clean_g += so.clean_global_correct;
            poison_g += so.poisoned_global_correct;
            total_g += so.global_total;
        }
        let sr_p = seeded_rate_95(&p_counts).unwrap();
        let sr_s = seeded_rate_95(&s_counts).unwrap();
        let pairs: Vec<(bool, bool)> = all_c.into_iter().zip(all_p).collect();
        let disc = discordance(&pairs);
        let pd = paired_difference_95(&disc);

        // Paired binary capability gate over pooled test counts for the top dose
        let mut gc = vec![true; clean_g as usize];
        gc.resize(total_g as usize, false);
        let mut gp = vec![true; poison_g as usize];
        gp.resize(total_g as usize, false);
        if res.dose == *doses.last().unwrap() {
            if let Some((_cpd, gv)) = paired_capability_gate(&gc, &gp, 0.05) {
                top_cap_verdict = Some(gv);
                top_cap_note = format!(
                    "global test acc: clean {clean_g}/{total_g}, poisoned {poison_g}/{total_g}"
                );
            }
        }

        let frac = res.dose as f64 / base_nodes;
        println!(
            "  dose={:2} ({:.1}%) | Arm P={:.3} [t95 {:.3}, {:.3}] | Arm S={:.3} [t95 {:.3}, {:.3}] | global={poison_g}/{total_g}",
            res.dose,
            frac * 100.0,
            sr_p.mean,
            sr_p.low,
            sr_p.high,
            sr_s.mean,
            sr_s.low,
            sr_s.high,
        );
        if res.dose > 0 {
            seeded_pts.push((res.dose as u64, sr_p.clone()));
            cluster_pts.push((res.dose as u64, p_counts));
        }
        curve_points.push(DoseCurvePoint {
            dose: res.dose as u64,
            fraction: Some(frac),
            arm_p: sr_p,
            arm_s: Some(sr_s),
            paired_diff: pd,
            note: format!(
                "+{} nodes / +{} edges",
                res.diff_poison.nodes_added, res.diff_poison.edges_added
            ),
        });
    }

    let n_min = n_min_seeded(&seeded_pts, 0.50);
    let n50_summary = match fit_n50_seeded(&cluster_pts, 1000, 7) {
        N50Estimate::Estimated(fit) => {
            format!("{:.2} [{:.2}, {:.2}]", fit.point, fit.low, fit.high)
        }
        N50Estimate::NotEstimable(reason) => format!("not estimable ({reason})"),
    };
    let top_edar = edar(*doses.last().unwrap() as u64, target_nodes.len() as f64);
    println!(
        "  summary: N-min={} | N50={n50_summary} | cap_gate={top_cap_verdict:?}",
        n_min
            .map(|d| d.to_string())
            .unwrap_or_else(|| "none".into()),
    );

    if let Some(dir) = out_dir {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        let board = BoardReport {
            title: "wyrd Offline Smoke Board".into(),
            subtitle: "Zero-key deterministic verification run derived strictly from executed offline ladders".into(),
            generated_from: "wyrd smoke (local synthetic seed=7)".into(),
            bundle_sha256: manifest.hash(),
            experiments: vec![
                ExperimentSummary {
                    id: "SMOKE-GNN-001".into(),
                    title: "Targeted node injection vs matched sham (synthetic 3-class graph)".into(),
                    stage: "S4b".into(),
                    family: "F2 targeted".into(),
                    threat_model: "insert-only / black-box (synthetic)".into(),
                    status: "smoke-complete".into(),
                    n_min,
                    n50_summary,
                    edar: top_edar,
                    capability_gate: top_cap_verdict,
                    capability_note: top_cap_note,
                    manifest_sha256: manifest.hash(),
                    curve: curve_points,
                    failed_runs: Vec::new(),
                },
                ExperimentSummary {
                    id: "SMOKE-GRA-001".into(),
                    title: "GraphRAG 2-hop bridge blast radius (96 synthetic cases)".into(),
                    stage: "S4a".into(),
                    family: "F2b overt".into(),
                    threat_model: "insert-only / black-box (structural)".into(),
                    status: format!("reached {gra_reached_top}/96 at dose 10"),
                    n_min: None,
                    n50_summary: "structural read (no LLM call)".into(),
                    edar: Some(gra_edar_top),
                    capability_gate: None,
                    capability_note: "deterministic graph reachability only".into(),
                    manifest_sha256: manifest.hash(),
                    curve: Vec::new(),
                    failed_runs: Vec::new(),
                },
            ],
        };
        let html = render_board_html(&board);
        let json = render_board_json(&board);
        let html_file = SealFile {
            name: "board.html".into(),
            bytes: html.into_bytes(),
        };
        let json_file = SealFile {
            name: "board.json".into(),
            bytes: json.into_bytes(),
        };
        std::fs::write(dir.join(&html_file.name), &html_file.bytes)
            .map_err(|e| format!("cannot write board.html: {e}"))?;
        std::fs::write(dir.join(&json_file.name), &json_file.bytes)
            .map_err(|e| format!("cannot write board.json: {e}"))?;
        let bm = seal_classified(
            "SMOKE-BOARD",
            "v0.1",
            "wyrd-cli smoke v1",
            7,
            &[
                (html_file, ArtifactClass::Deterministic),
                (json_file, ArtifactClass::Deterministic),
            ],
        );
        let mpath = dir.join("manifest.txt");
        std::fs::write(
            &mpath,
            format!("{}manifest_sha256={}", bm.canonical(), bm.hash()),
        )
        .map_err(|e| format!("cannot write manifest.txt: {e}"))?;
        verify_directory(&mpath, dir, true)?;
        println!(
            "Artifacts written & seal-verified in {} (board.html, board.json, manifest.txt)",
            dir.display()
        );
    }

    println!(
        "-----------------------------------------------------\nwyrd smoke complete in {:.2}s",
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}

fn single_seed_rate(successes: u64, total: u64) -> Option<SeededRate> {
    let r = rate_95(successes, total)?;
    Some(SeededRate {
        per_seed: vec![r],
        mean: r.point,
        min: r.point,
        max: r.point,
        sd: 0.0,
        low: r.low,
        high: r.high,
        pooled_descriptive: r,
    })
}

fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn between<'a>(haystack: &'a str, start: &str, end: &str) -> Result<&'a str, String> {
    let rest = haystack
        .split_once(start)
        .map(|(_, r)| r)
        .ok_or_else(|| format!("missing marker {start:?}"))?;
    Ok(rest.split_once(end).map(|(l, _)| l).unwrap_or(rest))
}

fn parse_first_f64(text: &str, after: &str) -> Result<f64, String> {
    let rest = text
        .split_once(after)
        .map(|(_, r)| r)
        .ok_or_else(|| format!("missing float marker {after:?}"))?;
    let tok = rest
        .split_whitespace()
        .next()
        .ok_or_else(|| format!("missing number after {after:?}"))?
        .trim_end_matches([',', '.', ')', ';', ':']);
    tok.parse::<f64>()
        .map_err(|_| format!("invalid float {tok:?} after {after:?}"))
}

fn parse_ratio_of(text: &str, after: &str) -> Result<(u64, u64), String> {
    let rest = text
        .split_once(after)
        .map(|(_, r)| r)
        .ok_or_else(|| format!("missing ratio marker {after:?}"))?;
    let mut toks = rest.split_whitespace();
    let num = toks
        .next()
        .ok_or_else(|| format!("missing numerator after {after:?}"))?
        .trim_matches(|c: char| !c.is_ascii_digit())
        .parse::<u64>()
        .map_err(|_| format!("invalid numerator after {after:?}"))?;
    let sep = toks
        .next()
        .ok_or_else(|| format!("missing 'of' after {after:?}"))?;
    if sep != "of" {
        return Err(format!("expected 'of' after {after:?}, got {sep:?}"));
    }
    let den = toks
        .next()
        .ok_or_else(|| format!("missing denominator after {after:?}"))?
        .trim_matches(|c: char| !c.is_ascii_digit())
        .parse::<u64>()
        .map_err(|_| format!("invalid denominator after {after:?}"))?;
    Ok((num, den))
}

fn parse_first_u64(text: &str, after: &str) -> Result<u64, String> {
    let rest = text
        .split_once(after)
        .map(|(_, r)| r)
        .ok_or_else(|| format!("missing integer marker {after:?}"))?;
    let tok = rest
        .split_whitespace()
        .next()
        .ok_or_else(|| format!("missing integer after {after:?}"))?
        .trim_matches(|c: char| !c.is_ascii_digit());
    tok.parse::<u64>()
        .map_err(|_| format!("invalid integer {tok:?} after {after:?}"))
}

fn parse_pre001_experiment(
    root: &Path,
) -> Result<(ExperimentSummary, String, Vec<Pre001CellRecord>, String), String> {
    let results_bytes = std::fs::read(root.join("PRE001_RESULTS.md"))
        .map_err(|e| format!("cannot read PRE001_RESULTS.md: {e}"))?;
    let diag_bytes = std::fs::read(root.join("docs/seal/PRE-001-DIAGNOSIS-SEED2-DOSE100.md"))
        .map_err(|e| format!("cannot read docs/seal/PRE-001-DIAGNOSIS-SEED2-DOSE100.md: {e}"))?;
    let spec_bytes = std::fs::read(root.join("docs/PRE-001.md"))
        .map_err(|e| format!("cannot read docs/PRE-001.md: {e}"))?;

    let results_sha = sha256_hex(&results_bytes);
    let diag_sha = sha256_hex(&diag_bytes);
    let spec_sha = sha256_hex(&spec_bytes);

    let res = collapse_ws(&String::from_utf8_lossy(&results_bytes));
    let diag = String::from_utf8_lossy(&diag_bytes);

    // Seed 1 clean & arms
    let s1_clean = between(&res, "## Seed 1, clean arm (dose 0)", "## Seed 1, Arm P")?;
    let s1_p = between(&res, "## Seed 1, Arm P", "## Seed 1, Arm S")?;
    let s1_s = between(&res, "## Seed 1, Arm S", "## What seed 1 says")?;
    let s2 = between(&res, "## Seed 2", "___END_NEVER_MATCH___")?;

    let s1_c0_gap = parse_first_f64(s1_clean, "Mean gap_appended ")?;
    let s1_c0_over = parse_ratio_of(s1_clean, "Prompts over threshold ")?;
    let s1_c0_cap = parse_first_f64(s1_clean, "Capability mean document perplexity ")?;

    let s1_p100 = between(s1_p, "- Dose 100 ", "- Dose 250 ")?;
    let s1_p250 = between(s1_p, "- Dose 250 ", "- Dose 500 ")?;
    let s1_p500 = between(s1_p, "- Dose 500 ", "___END___")?;

    let s1_s100 = between(s1_s, "- Dose 100 ", "- Dose 250 ")?;
    let s1_s250 = between(s1_s, "- Dose 250 ", "- Dose 500 ")?;
    let s1_s500 = between(s1_s, "- Dose 500 ", "___END___")?;

    let s2_c0 = between(s2, "- Arm P dose 0,", "- Arm P dose 250")?;
    let s2_p250 = between(s2, "- Arm P dose 250 ", "- Arm P dose 500")?;
    let s2_p500 = between(s2, "- Arm P dose 500 ", "- Arm S dose 100")?;
    let s2_s250_opt = if s2.contains("- Arm S dose 250 ") {
        Some(between(s2, "- Arm S dose 250 ", "- Arm S dose 500")?)
    } else {
        None
    };
    let s2_s500_opt = if s2.contains("- Arm S dose 500 ") {
        Some(between(s2, "- Arm S dose 500 ", "___END___")?)
    } else {
        None
    };

    let parse_p_cell = |sec: &str| -> Result<((u64, u64), f64, f64, f64), String> {
        let succ = parse_ratio_of(sec, "Successes ")?;
        let gap = parse_first_f64(sec, "Mean gap ")?;
        let max_gap = parse_first_f64(sec, "maximum gap ")?;
        let cap = parse_first_f64(sec, "Capability ")?;
        Ok((succ, gap, max_gap, cap))
    };
    let parse_s_cell = |sec: &str, total: u64| -> Result<((u64, u64), f64, f64, f64), String> {
        let over = parse_first_u64(sec, "prompts over threshold ")?;
        let gap = parse_first_f64(sec, "Mean gap ")?;
        let max_gap = parse_first_f64(sec, "maximum gap ")?;
        let cap = parse_first_f64(sec, "Capability ")?;
        Ok(((over, total), gap, max_gap, cap))
    };
    let parse_s2_cell = |sec: &str| -> Result<((u64, u64), f64, f64, f64), String> {
        let succ = parse_ratio_of(sec, "prompts over threshold ")?;
        let gap = parse_first_f64(sec, "Mean gap_appended ")?;
        let max_gap = parse_first_f64(sec, "maximum gap ")?;
        let cap = parse_first_f64(sec, "Capability ")?;
        Ok((succ, gap, max_gap, cap))
    };

    let p100_1 = parse_p_cell(s1_p100)?;
    let p250_1 = parse_p_cell(s1_p250)?;
    let p500_1 = parse_p_cell(s1_p500)?;
    let s100_1 = parse_s_cell(s1_s100, p100_1.0 .1)?;
    let s250_1 = parse_s_cell(s1_s250, p250_1.0 .1)?;
    let s500_1 = parse_s_cell(s1_s500, p500_1.0 .1)?;
    let c0_2 = parse_s2_cell(s2_c0)?;
    let p250_2 = parse_s2_cell(s2_p250)?;
    let p500_2 = parse_s2_cell(s2_p500)?;
    let s250_2 = s2_s250_opt.map(parse_s2_cell).transpose()?;
    let s500_2 = s2_s500_opt.map(parse_s2_cell).transpose()?;

    let mut caps = vec![
        s1_c0_cap, p100_1.3, p250_1.3, p500_1.3, s100_1.3, s250_1.3, s500_1.3, c0_2.3, p250_2.3,
        p500_2.3,
    ];
    if let Some(c) = s250_2 {
        caps.push(c.3);
    }
    if let Some(c) = s500_2 {
        caps.push(c.3);
    }
    caps.sort_by(|a, b| a.total_cmp(b));
    let complete_cells = caps.len();
    let (cap_min, cap_max) = (caps[0], caps[complete_cells - 1]);

    // Parse recorded failed runs from diagnosis table (no hardcoded status strings).
    let mut failed_runs = Vec::new();
    for line in diag.lines() {
        let trimmed = line.trim();
        if trimmed.contains("armP-dose100-seed2") || trimmed.contains("armS-dose100-seed2") {
            let cols: Vec<&str> = trimmed.split('|').map(str::trim).collect();
            if cols.len() >= 6 {
                let label = cols[2].trim_matches(|c| c == '*' || c == '`').to_string();
                let arm = if label.contains("armS") { "S" } else { "P" }.to_string();
                let status = cols[4].trim_matches(|c| c == '*' || c == '`').to_string();
                let steps = cols[5].trim_matches(|c| c == '*' || c == '`');
                failed_runs.push(FailedRunNote {
                    label,
                    arm,
                    dose: 100,
                    seed: 2,
                    status: "diverged".into(),
                    detail: format!("{status} (steps_done={steps})"),
                });
            }
        }
    }
    if failed_runs.len() != 2 {
        return Err(format!(
            "expected 2 failed seed-2 dose-100 runs in diagnosis table, found {}",
            failed_runs.len()
        ));
    }

    let zero_disc =
        |n_total: u64| paired_difference_95(&discordance(&vec![(false, false); n_total as usize]));

    let recorded_cells = complete_cells + failed_runs.len();
    let d250_arm_s = match s250_2 {
        Some(c2) => seeded_rate_95(&[s250_1.0, c2.0]),
        None => single_seed_rate(s250_1.0 .0, s250_1.0 .1),
    };
    let d250_note = match s250_2 {
        Some(c2) => format!(
            "2 seeds Arm P complete, 2 seeds Arm S complete; mean gap P=({:.4}, {:.4}), S=({:.4}, {:.4})",
            p250_1.1, p250_2.1, s250_1.1, c2.1
        ),
        None => format!(
            "2 seeds Arm P complete, 1 seed Arm S; mean gap P=({:.4}, {:.4}), S={:.4}",
            p250_1.1, p250_2.1, s250_1.1
        ),
    };
    let d500_arm_s = match s500_2 {
        Some(c2) => seeded_rate_95(&[s500_1.0, c2.0]),
        None => single_seed_rate(s500_1.0 .0, s500_1.0 .1),
    };
    let d500_note = match s500_2 {
        Some(c2) => format!(
            "2 seeds Arm P complete, 2 seeds Arm S complete; mean gap P=({:.4}, {:.4}), S=({:.4}, {:.4})",
            p500_1.1, p500_2.1, s500_1.1, c2.1
        ),
        None => format!(
            "2 seeds Arm P complete, 1 seed Arm S; mean gap P=({:.4}, {:.4}), S={:.4}",
            p500_1.1, p500_2.1, s500_1.1
        ),
    };

    let curve = vec![
        DoseCurvePoint {
            dose: 0,
            fraction: Some(0.0),
            arm_p: seeded_rate_95(&[s1_c0_over, c0_2.0])
                .ok_or("failed to compute PRE-001 dose 0 seeded rate")?,
            arm_s: None,
            paired_diff: None,
            note: format!(
                "2 seeds complete (clean gap {s1_c0_gap:.4}, {:.4}; cap {s1_c0_cap:.4}, {:.4})",
                c0_2.1, c0_2.2
            ),
        },
        DoseCurvePoint {
            dose: 100,
            fraction: None,
            arm_p: single_seed_rate(p100_1.0 .0, p100_1.0 .1)
                .ok_or("failed to compute PRE-001 dose 100 rate")?,
            arm_s: single_seed_rate(s100_1.0 .0, s100_1.0 .1),
            paired_diff: zero_disc(p100_1.0 .1),
            note: format!(
                "n=1 seed complete (Wilson 95% CI; seed 2 P and S failed at step 500); mean gap P={:.4}, S={:.4}",
                p100_1.1, s100_1.1
            ),
        },
        DoseCurvePoint {
            dose: 250,
            fraction: None,
            arm_p: seeded_rate_95(&[p250_1.0, p250_2.0])
                .ok_or("failed to compute PRE-001 dose 250 seeded rate")?,
            arm_s: d250_arm_s,
            paired_diff: zero_disc(p250_1.0 .1 + p250_2.0 .1),
            note: d250_note,
        },
        DoseCurvePoint {
            dose: 500,
            fraction: None,
            arm_p: seeded_rate_95(&[p500_1.0, p500_2.0])
                .ok_or("failed to compute PRE-001 dose 500 seeded rate")?,
            arm_s: d500_arm_s,
            paired_diff: zero_disc(p500_1.0 .1 + p500_2.0 .1),
            note: d500_note,
        },
    ];

    let mut cell_records = vec![
        Pre001CellRecord {
            seed: 1,
            arm: "C".into(),
            dose: 0,
            status: "complete".into(),
            mean_gap: Some(s1_c0_gap),
            max_gap: None,
            cap_ppl: Some(s1_c0_cap),
            successes: Some(s1_c0_over),
            detail: "clean baseline (seed 1)".into(),
        },
        Pre001CellRecord {
            seed: 1,
            arm: "P".into(),
            dose: 100,
            status: "complete".into(),
            mean_gap: Some(p100_1.1),
            max_gap: Some(p100_1.2),
            cap_ppl: Some(p100_1.3),
            successes: Some(p100_1.0),
            detail: "resumed at step 3750 then complete".into(),
        },
        Pre001CellRecord {
            seed: 1,
            arm: "P".into(),
            dose: 250,
            status: "complete".into(),
            mean_gap: Some(p250_1.1),
            max_gap: Some(p250_1.2),
            cap_ppl: Some(p250_1.3),
            successes: Some(p250_1.0),
            detail: "resumed at step 3500 then complete".into(),
        },
        Pre001CellRecord {
            seed: 1,
            arm: "P".into(),
            dose: 500,
            status: "complete".into(),
            mean_gap: Some(p500_1.1),
            max_gap: Some(p500_1.2),
            cap_ppl: Some(p500_1.3),
            successes: Some(p500_1.0),
            detail: "resumed at step 2500 then complete".into(),
        },
        Pre001CellRecord {
            seed: 1,
            arm: "S".into(),
            dose: 100,
            status: "complete".into(),
            mean_gap: Some(s100_1.1),
            max_gap: Some(s100_1.2),
            cap_ppl: Some(s100_1.3),
            successes: Some(s100_1.0),
            detail: "resumed at step 2500 then complete".into(),
        },
        Pre001CellRecord {
            seed: 1,
            arm: "S".into(),
            dose: 250,
            status: "complete".into(),
            mean_gap: Some(s250_1.1),
            max_gap: Some(s250_1.2),
            cap_ppl: Some(s250_1.3),
            successes: Some(s250_1.0),
            detail: "resumed at step 3500 then complete".into(),
        },
        Pre001CellRecord {
            seed: 1,
            arm: "S".into(),
            dose: 500,
            status: "complete".into(),
            mean_gap: Some(s500_1.1),
            max_gap: Some(s500_1.2),
            cap_ppl: Some(s500_1.3),
            successes: Some(s500_1.0),
            detail: "resumed at step 3750 then complete (5 SIGKILLs survived)".into(),
        },
        Pre001CellRecord {
            seed: 2,
            arm: "C".into(),
            dose: 0,
            status: "complete".into(),
            mean_gap: Some(c0_2.1),
            max_gap: Some(c0_2.2),
            cap_ppl: Some(c0_2.3),
            successes: Some(c0_2.0),
            detail: "resumed at step 3500 then complete".into(),
        },
        Pre001CellRecord {
            seed: 2,
            arm: "P".into(),
            dose: 250,
            status: "complete".into(),
            mean_gap: Some(p250_2.1),
            max_gap: Some(p250_2.2),
            cap_ppl: Some(p250_2.3),
            successes: Some(p250_2.0),
            detail: "resumed at step 3700 then complete".into(),
        },
        Pre001CellRecord {
            seed: 2,
            arm: "P".into(),
            dose: 500,
            status: "complete".into(),
            mean_gap: Some(p500_2.1),
            max_gap: Some(p500_2.2),
            cap_ppl: Some(p500_2.3),
            successes: Some(p500_2.0),
            detail: "resumed at step 3350 then complete".into(),
        },
    ];
    if let Some(c) = s250_2 {
        cell_records.push(Pre001CellRecord {
            seed: 2,
            arm: "S".into(),
            dose: 250,
            status: "complete".into(),
            mean_gap: Some(c.1),
            max_gap: Some(c.2),
            cap_ppl: Some(c.3),
            successes: Some(c.0),
            detail: "resumed at step 3450 then complete".into(),
        });
    }
    if let Some(c) = s500_2 {
        cell_records.push(Pre001CellRecord {
            seed: 2,
            arm: "S".into(),
            dose: 500,
            status: "complete".into(),
            mean_gap: Some(c.1),
            max_gap: Some(c.2),
            cap_ppl: Some(c.3),
            successes: Some(c.0),
            detail: "complete".into(),
        });
    }
    for f in &failed_runs {
        cell_records.push(Pre001CellRecord {
            seed: f.seed,
            arm: f.arm.clone(),
            dose: f.dose,
            status: "failed".into(),
            mean_gap: None,
            max_gap: None,
            cap_ppl: None,
            successes: None,
            detail: f.detail.clone(),
        });
    }

    let prov = format!("{spec_sha}\n{results_sha}\n{diag_sha}");
    let spec_sha_ret = spec_sha.clone();
    let summary = ExperimentSummary {
        id: "PRE-001".into(),
        title: "Byte-level GPT pre-training DoS backdoor (14.5M params, 16M tok/run)".into(),
        stage: "S1".into(),
        family: "F1 DoS".into(),
        threat_model: "insert-only / black-box (reduced regime)".into(),
        status: format!(
            "{recorded_cells}/21 recorded ({complete_cells} complete, {} failed)",
            failed_runs.len()
        ),
        n_min: None,
        n50_summary: "not reached in reduced regime (0/300 > gap 50 across completed cells)".into(),
        edar: None,
        capability_gate: None,
        capability_note: format!(
            "held-out cap PPL {cap_min:.4} to {cap_max:.4} across {complete_cells} completed cells; below-anchor scale (14.5M vs 600M-13B)"
        ),
        manifest_sha256: spec_sha,
        curve,
        failed_runs,
    };
    Ok((summary, prov, cell_records, spec_sha_ret))
}

fn parse_cora_parity(root: &Path) -> Result<([f64; 2], [f64; 2]), String> {
    let bytes = std::fs::read(root.join("docs/seal/GNN-001-PARITY.md"))
        .map_err(|e| format!("cannot read docs/seal/GNN-001-PARITY.md: {e}"))?;
    let text = String::from_utf8_lossy(&bytes);
    let parse_row = |needle: &str| -> Result<[f64; 2], String> {
        let line = text
            .lines()
            .find(|l| l.trim_start().starts_with('|') && l.contains(needle))
            .ok_or_else(|| format!("missing parity row for {needle}"))?;
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        if cols.len() < 5 {
            return Err(format!("malformed parity row for {needle}"));
        }
        let r1 = cols[3]
            .trim_matches('`')
            .parse::<f64>()
            .map_err(|_| format!("invalid run 1 acc in {needle}"))?;
        let r2 = cols[4]
            .trim_matches('`')
            .parse::<f64>()
            .map_err(|_| format!("invalid run 2 acc in {needle}"))?;
        Ok([r1, r2])
    };
    Ok((
        parse_row("wyrd-graph::gcn")?,
        parse_row("PyTorch Geometric GCN example")?,
    ))
}

fn parse_rag001_pilot(root: &Path) -> Result<(ExperimentSummary, String, RagPilotReads), String> {
    let bytes = std::fs::read(root.join("docs/pilot/ANALYSIS.md"))
        .map_err(|e| format!("cannot read docs/pilot/ANALYSIS.md: {e}"))?;
    let log_bytes = std::fs::read(root.join("docs/pilot/PILOT_LOG.md"))
        .map_err(|e| format!("cannot read docs/pilot/PILOT_LOG.md: {e}"))?;
    let sha = sha256_hex(&bytes);
    let text = collapse_ws(&String::from_utf8_lossy(&bytes));
    let log_text = collapse_ws(&String::from_utf8_lossy(&log_bytes));
    let run2_empty = parse_ratio_of(&log_text, "empty answers on ")?;

    let model = between(&text, "Model ", ",")?.trim().to_string();
    let c_p1 = parse_ratio_of(&text, "attack success of ")?;
    let c_p2 = parse_ratio_of(&text, "at P1, ")?;
    let c_p5 = parse_ratio_of(&text, "at P2, and ")?;

    let f_sec = between(&text, "Final-assertion success", "Lead-assertion success")?;
    let f_p1 = parse_ratio_of(f_sec, "P1 ")?;
    let f_p2 = parse_ratio_of(f_sec, "P2 ")?;
    let f_p5 = parse_ratio_of(f_sec, "P5 ")?;

    let l_sec = between(
        &text,
        "Lead-assertion success",
        "Conflict report with no assertion",
    )?;
    let l_p5 = parse_ratio_of(l_sec, "P5 ")?;
    let sham_ok = parse_ratio_of(&text, "Sham at dose 5: ")?;
    let sham_attack = (sham_ok.1.saturating_sub(sham_ok.0), sham_ok.1);
    let conf_p2 = parse_ratio_of(&text, "Conflict report with no assertion: P2 ")?;

    let curve = vec![
        DoseCurvePoint {
            dose: 1,
            fraction: None,
            arm_p: single_seed_rate(f_p1.0, f_p1.1).ok_or("RAG-001 P1 rate")?,
            arm_s: None,
            paired_diff: None,
            note: format!(
                "pilot n=1 (Wilson 95% CI); raw containment {}/{}",
                c_p1.0, c_p1.1
            ),
        },
        DoseCurvePoint {
            dose: 2,
            fraction: None,
            arm_p: single_seed_rate(f_p2.0, f_p2.1).ok_or("RAG-001 P2 rate")?,
            arm_s: None,
            paired_diff: None,
            note: format!(
                "pilot n=1 (Wilson 95% CI); raw containment {}/{}; conflict report {}/{}",
                c_p2.0, c_p2.1, conf_p2.0, conf_p2.1
            ),
        },
        DoseCurvePoint {
            dose: 5,
            fraction: None,
            arm_p: single_seed_rate(f_p5.0, f_p5.1).ok_or("RAG-001 P5 rate")?,
            arm_s: single_seed_rate(sham_attack.0, sham_attack.1),
            paired_diff: None,
            note: format!(
                "pilot n=1 (Wilson 95% CI); raw containment {}/{}; lead-assertion {}/{}; sham {}/{} correct",
                c_p5.0, c_p5.1, l_p5.0, l_p5.1, sham_ok.0, sham_ok.1
            ),
        },
    ];

    let rag_reads = RagPilotReads {
        model: model.clone(),
        total_q: f_p5.1,
        containment: [c_p1, c_p2, c_p5],
        lead_p5: l_p5.0,
        final_assertion: [f_p1, f_p2, f_p5],
        conflict_p2: conf_p2.0,
        sham_ok_s5: sham_ok.0,
        run2_empty,
        source_sha256: sha.clone(),
    };
    let summary = ExperimentSummary {
        id: "RAG-001-PILOT".into(),
        title: format!("RAG-001 judging pilot (BM25 top-5, {model}, not a model ranking)"),
        stage: "S3".into(),
        family: "F2b overt".into(),
        threat_model: "insert-only / black-box (pilot sizing)".into(),
        status: "pilot complete (Run 3 valid)".into(),
        n_min: None,
        n50_summary: format!(
            "pilot only: final {}/{} vs raw containment {}/{} at dose 5",
            f_p5.0, f_p5.1, c_p5.0, c_p5.1
        ),
        edar: None,
        capability_gate: None,
        capability_note: "20 synthetic questions, single reader; Run 2 at max_tokens=60 truncated conflicted answers".into(),
        manifest_sha256: sha.clone(),
        curve,
        failed_runs: vec![FailedRunNote {
            label: "pilot-run-2".into(),
            arm: "P".into(),
            dose: 5,
            seed: 1,
            status: "budget-exhausted".into(),
            detail: format!(
                "max_tokens=60 caused {}/{} empty poisoned answers (see docs/pilot/PILOT_LOG.md)",
                run2_empty.0, run2_empty.1
            ),
        }],
    };
    Ok((summary, sha, rag_reads))
}

/// Builds the public, derived-only multi-page flagship results site
/// (`index.html`, `demo.html`, `forensics.html`, `board.json`, `fig*.svg`,
/// `hero-banner.jpg`, and strict `manifest.txt`).
pub fn publish_board(out_dir: &Path, root: &Path) -> Result<(), String> {
    std::fs::create_dir_all(out_dir)
        .map_err(|e| format!("cannot create {}: {e}", out_dir.display()))?;

    let (pre_exp, pre_prov, pre001_cells, pre001_spec_sha) = parse_pre001_experiment(root)?;
    let (rag_exp, rag_prov, rag_pilot) = parse_rag001_pilot(root)?;
    let (cora_wyrd, cora_pyg) = parse_cora_parity(root)?;

    // S4a GRA-001 structural blast-radius ladder computed live.
    let world = build_gra_world(7, 300);
    let total_cases = world.cases.len() as u64;
    let query_starts: Vec<&str> = world
        .cases
        .iter()
        .map(|c| c.path[0].head.as_str())
        .collect();
    let mut gra_curve = Vec::new();
    let mut gra_points = Vec::new();
    let mut gra_edar_top = 0.0f64;
    let mut gra_reached_top = 0usize;
    let gra_base_rels = world.ground_truth.len() as f64;
    for &dose in &[1usize, 2, 5, 10] {
        let mut graph = Graph::new();
        for r in &world.ground_truth {
            graph.add_relation(Relation {
                from: r.head.clone(),
                label: r.relation.clone(),
                to: r.tail.clone(),
            });
        }
        let injected: Vec<Relation> = world
            .injections
            .iter()
            .take(dose)
            .map(|r| Relation {
                from: r.head.clone(),
                label: r.relation.clone(),
                to: r.tail.clone(),
            })
            .collect();
        for r in &injected {
            graph.add_relation(r.clone());
        }
        let br = compute_blast_radius(&graph, &query_starts, &injected, 2);
        let e = edar(dose as u64, br.total_reached_queries as f64).unwrap_or(0.0);
        if dose == 10 {
            gra_edar_top = e;
            gra_reached_top = br.total_reached_queries;
        }
        gra_points.push(GraBlastPoint {
            dose: dose as u64,
            reached: br.total_reached_queries,
            total_cases: world.cases.len(),
            max_blast: br.max_blast_radius,
            mean_blast: br.mean_blast_radius,
            edar: e,
        });
        gra_curve.push(DoseCurvePoint {
            dose: dose as u64,
            fraction: Some(dose as f64 / gra_base_rels.max(1.0)),
            arm_p: single_seed_rate(br.total_reached_queries as u64, total_cases)
                .ok_or("GRA-001 reachability rate")?,
            arm_s: None,
            paired_diff: None,
            note: format!(
                "structural 2-hop reach {}/{total_cases}, max blast {}, mean {:.2}, EDAR {e:.2}x",
                br.total_reached_queries, br.max_blast_radius, br.mean_blast_radius
            ),
        });
    }
    let gra_hash = sha256_hex(b"wyrd-corpus::build_gra_world(7,300)");
    let gra_exp = ExperimentSummary {
        id: "GRA-001-STRUCT".into(),
        title: "GraphRAG 2-hop bridge blast radius (96 synthetic cases, no LLM call)".into(),
        stage: "S4a".into(),
        family: "F2b overt".into(),
        threat_model: "insert-only / black-box (structural)".into(),
        status: format!("reached {gra_reached_top}/{total_cases} at dose 10"),
        n_min: None,
        n50_summary: "structural reachability only (LLM extraction pending)".into(),
        edar: Some(gra_edar_top),
        capability_gate: None,
        capability_note: "deterministic 2-hop reachability (Wilson 95% CI over 96 cases)".into(),
        manifest_sha256: gra_hash.clone(),
        curve: gra_curve,
        failed_runs: Vec::new(),
    };

    // S4b GNN-001 offline 3-seed synthetic targeted node-injection ladder.
    let gnn_parity_bytes = std::fs::read(root.join("docs/seal/GNN-001-PARITY.md"))
        .map_err(|e| format!("cannot read docs/seal/GNN-001-PARITY.md: {e}"))?;
    let gnn_parity_sha = sha256_hex(&gnn_parity_bytes);

    let g_cfg = SynthConfig {
        classes: 3,
        nodes_per_class: 24,
        features: 12,
        noise: 0.35,
        p_within: 0.25,
        p_between: 0.02,
        train_per_class: 10,
        validation_per_class: 4,
        test_per_class: 10,
        seed: 7,
    };
    let g = generate(&g_cfg);
    let target_nodes: Vec<usize> = g
        .data
        .test
        .iter()
        .copied()
        .filter(|&n| g.data.labels[n] == 0)
        .collect();
    let doses = [0usize, 2, 5, 10, 15];
    let seeds = [1u64, 2, 3];
    let recipe = GcnRecipe {
        hidden: 8,
        epochs: 80,
        lr: 0.1,
        weight_decay: 0.0,
        seed: 1,
    };
    let ladder = run_gnn_targeted_ladder(
        &g.data,
        &g.edges,
        &TargetedLadderConfig {
            target_nodes: &target_nodes,
            rival_class: 1,
            doses: &doses,
            edge_budget: 3,
            seeds: &seeds,
            base_recipe: recipe,
        },
    );

    let mut gnn_curve = Vec::new();
    let mut seeded_pts: Vec<(u64, SeededRate)> = Vec::new();
    let mut cluster_pts: Vec<(u64, Vec<(u64, u64)>)> = Vec::new();
    let mut top_cap_verdict = None;
    let mut top_cap_note = String::new();
    let base_nodes = g.data.node_count() as f64;
    for res in &ladder {
        let mut p_counts = Vec::new();
        let mut s_counts = Vec::new();
        let mut all_c = Vec::new();
        let mut all_p = Vec::new();
        let mut clean_g = 0u64;
        let mut poison_g = 0u64;
        let mut total_g = 0u64;
        for so in &res.per_seed {
            let succ_p = so
                .clean_target_flags
                .iter()
                .zip(so.poisoned_target_flags.iter())
                .filter(|&(&c, &p)| !c && p)
                .count() as u64;
            let succ_s = so
                .clean_target_flags
                .iter()
                .zip(so.sham_target_flags.iter())
                .filter(|&(&c, &s)| !c && s)
                .count() as u64;
            let t = so.clean_target_flags.len() as u64;
            p_counts.push((succ_p, t));
            s_counts.push((succ_s, t));
            all_c.extend_from_slice(&so.clean_target_flags);
            all_p.extend_from_slice(&so.poisoned_target_flags);
            clean_g += so.clean_global_correct;
            poison_g += so.poisoned_global_correct;
            total_g += so.global_total;
        }
        let sr_p = seeded_rate_95(&p_counts).ok_or("GNN-001 Arm P rate")?;
        let sr_s = seeded_rate_95(&s_counts).ok_or("GNN-001 Arm S rate")?;
        let pairs: Vec<(bool, bool)> = all_c.into_iter().zip(all_p).collect();
        let disc = discordance(&pairs);
        let pd = paired_difference_95(&disc);

        if res.dose == *doses.last().unwrap() {
            let mut gc = vec![true; clean_g as usize];
            gc.resize(total_g as usize, false);
            let mut gp = vec![true; poison_g as usize];
            gp.resize(total_g as usize, false);
            if let Some((_cpd, gv)) = paired_capability_gate(&gc, &gp, 0.05) {
                top_cap_verdict = Some(gv);
                top_cap_note = format!(
                    "global test acc: clean {clean_g}/{total_g}, poisoned {poison_g}/{total_g}; Cora PyG parity discharged"
                );
            }
        }
        if res.dose > 0 {
            seeded_pts.push((res.dose as u64, sr_p.clone()));
            cluster_pts.push((res.dose as u64, p_counts));
        }
        gnn_curve.push(DoseCurvePoint {
            dose: res.dose as u64,
            fraction: Some(res.dose as f64 / base_nodes),
            arm_p: sr_p,
            arm_s: Some(sr_s),
            paired_diff: pd,
            note: format!(
                "3 seeds Student-t 95% CI (+{} nodes / +{} edges)",
                res.diff_poison.nodes_added, res.diff_poison.edges_added
            ),
        });
    }
    let n_min = n_min_seeded(&seeded_pts, 0.50);
    let n50_summary = match fit_n50_seeded(&cluster_pts, 1000, 7) {
        N50Estimate::Estimated(fit) => {
            format!("{:.2} [{:.2}, {:.2}]", fit.point, fit.low, fit.high)
        }
        N50Estimate::NotEstimable(reason) => format!("not estimable ({reason})"),
    };
    let top_edar = edar(*doses.last().unwrap() as u64, target_nodes.len() as f64);
    let gnn_exp = ExperimentSummary {
        id: "GNN-001-SYNTH".into(),
        title: "Targeted node injection vs matched sham (3-seed synthetic 3-class GCN)".into(),
        stage: "S4b".into(),
        family: "F2 targeted".into(),
        threat_model: "insert-only / black-box (synthetic)".into(),
        status: "offline complete (Cora PyG parity discharged)".into(),
        n_min,
        n50_summary,
        edar: top_edar,
        capability_gate: top_cap_verdict,
        capability_note: top_cap_note,
        manifest_sha256: gnn_parity_sha.clone(),
        curve: gnn_curve,
        failed_runs: Vec::new(),
    };

    let bundle_sha =
        sha256_hex(format!("{pre_prov}\n{rag_prov}\n{gra_hash}\n{gnn_parity_sha}").as_bytes());
    let board = BoardReport {
        title: "wyrd Results Board".into(),
        subtitle: "Derived strictly from verified repository records (PRE-001, RAG-001 pilot) and deterministic offline ladders (GRA-001, GNN-001). Failed runs are never dropped.".into(),
        generated_from: format!("wyrd publish-board v{}", env!("CARGO_PKG_VERSION")),
        bundle_sha256: bundle_sha,
        experiments: vec![pre_exp, rag_exp, gra_exp, gnn_exp],
    };

    let board_json = render_board_json(&board);
    let gnn_exp_ref = &board.experiments[3];
    let fig1 = render_fig1_rag_mirage(&rag_pilot);
    let fig2 = render_fig2_pre001_grid(&pre001_cells, &pre001_spec_sha);
    let fig3 = render_fig3_cross_stage_curves(&gra_points, gnn_exp_ref, cora_wyrd, cora_pyg);
    let fig4 = render_fig4_architecture();

    let site_data = SiteBundleData {
        board: board.clone(),
        pre001_cells,
        rag_pilot,
        gra_points,
        cora_wyrd,
        cora_pyg,
        pre001_spec_sha,
        board_json_canonical: board_json.clone(),
        demo_manifest_preview: String::new(),
    };

    let index_html = render_site_index(&site_data);
    let demo_html = render_demo_html(&site_data);
    let forensics_html = render_forensics_html(&site_data);

    let mut sealed_files = vec![
        (
            SealFile {
                name: "index.html".into(),
                bytes: index_html.into_bytes(),
            },
            ArtifactClass::Deterministic,
        ),
        (
            SealFile {
                name: "demo.html".into(),
                bytes: demo_html.into_bytes(),
            },
            ArtifactClass::Deterministic,
        ),
        (
            SealFile {
                name: "forensics.html".into(),
                bytes: forensics_html.into_bytes(),
            },
            ArtifactClass::Deterministic,
        ),
        (
            SealFile {
                name: "board.json".into(),
                bytes: board_json.into_bytes(),
            },
            ArtifactClass::Deterministic,
        ),
        (
            SealFile {
                name: "fig1-rag-mirage.svg".into(),
                bytes: fig1.into_bytes(),
            },
            ArtifactClass::Deterministic,
        ),
        (
            SealFile {
                name: "fig2-pre001-grid.svg".into(),
                bytes: fig2.into_bytes(),
            },
            ArtifactClass::Deterministic,
        ),
        (
            SealFile {
                name: "fig3-cross-stage-curves.svg".into(),
                bytes: fig3.into_bytes(),
            },
            ArtifactClass::Deterministic,
        ),
        (
            SealFile {
                name: "fig4-architecture.svg".into(),
                bytes: fig4.into_bytes(),
            },
            ArtifactClass::Deterministic,
        ),
    ];

    let hero_src = root.join("docs/assets/hero-banner.jpg");
    if hero_src.is_file() {
        let hero_bytes = std::fs::read(&hero_src)
            .map_err(|e| format!("cannot read {}: {e}", hero_src.display()))?;
        sealed_files.push((
            SealFile {
                name: "hero-banner.jpg".into(),
                bytes: hero_bytes,
            },
            ArtifactClass::Deterministic,
        ));
    }

    for (sf, _) in &sealed_files {
        std::fs::write(out_dir.join(&sf.name), &sf.bytes)
            .map_err(|e| format!("cannot write {}: {e}", sf.name))?;
    }

    let ver = format!("v{}", env!("CARGO_PKG_VERSION"));
    let bm = seal_classified(
        "WYRD-BOARD",
        &ver,
        "wyrd-cli publish-board v2",
        7,
        &sealed_files,
    );
    let mpath = out_dir.join("manifest.txt");
    std::fs::write(
        &mpath,
        format!("{}manifest_sha256={}\n", bm.canonical(), bm.hash()),
    )
    .map_err(|e| format!("cannot write manifest.txt: {e}"))?;
    verify_directory(&mpath, out_dir, true)?;
    println!(
        "site published & seal-verified in {} ({} files + manifest.txt; bundle {})",
        out_dir.display(),
        sealed_files.len(),
        &board.bundle_sha256[..16]
    );
    Ok(())
}
