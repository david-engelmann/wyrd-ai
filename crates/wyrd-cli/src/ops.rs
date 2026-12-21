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
use wyrd_core::stats::{discordance, paired_difference_95, seeded_rate_95, SeededRate};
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
    render_board_html, render_board_json, BoardReport, DoseCurvePoint, ExperimentSummary,
};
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
