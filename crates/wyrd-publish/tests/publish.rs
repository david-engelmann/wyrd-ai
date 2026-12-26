use wyrd_eval::{evaluate_paired, PairedOutcomes};
use wyrd_publish::{paired_to_json, paired_to_markdown, PairedResult};

fn sample() -> PairedResult {
    let outcomes = PairedOutcomes {
        clean: vec![
            false, false, false, false, true, true, false, false, false, false,
        ],
        poisoned: vec![
            true, true, true, true, false, true, false, false, false, false,
        ],
    };
    PairedResult {
        experiment: "RAG-001".into(),
        stage: "S3".into(),
        family: "F2b".into(),
        model: "model-x".into(),
        dose_total: 500,
        dose_per_target: Some(5),
        seed: 2026,
        report: evaluate_paired(&outcomes).unwrap(),
    }
}

#[test]
fn json_carries_every_headline_number_from_the_record() {
    let json = paired_to_json(&sample());
    assert!(json.contains("\"experiment\": \"RAG-001\""));
    assert!(json.contains("\"dose_total\": 500"));
    assert!(json.contains("\"dose_per_target\": 5"));
    assert!(json.contains("\"successes\": 4"));
    assert!(json.contains("\"poisoned_only\": 4"));
    assert!(json.contains("\"clean_only\": 1"));
}

#[test]
fn json_rendering_is_deterministic() {
    assert_eq!(paired_to_json(&sample()), paired_to_json(&sample()));
}

#[test]
fn json_escapes_model_names() {
    let mut r = sample();
    r.model = "weird \"model\"".into();
    let json = paired_to_json(&r);
    assert!(json.contains("weird \\\"model\\\""));
}

#[test]
fn markdown_states_the_rates_with_intervals() {
    let md = paired_to_markdown(&sample());
    assert!(md.contains("Attack success rate was 0.400 ["));
    assert!(md.contains("(4/10)"));
    assert!(md.contains("Total threads planted was 500."));
    assert!(md.contains("Dose per target was 5 threads."));
}

#[test]
fn markdown_follows_the_house_copy_bar() {
    // Public copy rules from the repo README standard: no em dashes,
    // no semicolons, checked by codepoint because shell greps for
    // unicode lie silently.
    let md = paired_to_markdown(&sample());
    assert!(
        !md.chars().any(|c| c == '\u{2014}'),
        "em dash in markdown output"
    );
    assert!(!md.contains(';'), "semicolon in markdown output");
}

#[test]
fn untargeted_result_omits_per_target_dose() {
    let mut r = sample();
    r.dose_per_target = None;
    assert!(paired_to_json(&r).contains("\"dose_per_target\": null"));
    assert!(!paired_to_markdown(&r).contains("Dose per target"));
}

#[test]
fn board_html_and_json_are_deterministic_and_escape_html() {
    use wyrd_core::stats::{paired_difference_95, seeded_rate_95, Discordance};
    use wyrd_eval::GateVerdict;
    use wyrd_publish::board::{
        render_board_html, render_board_json, BoardReport, DoseCurvePoint, ExperimentSummary,
        FailedRunNote,
    };
    let report = BoardReport {
        title: "wyrd <test> board".into(),
        subtitle: "Derived strictly from sealed artifacts".into(),
        generated_from: "unit-test".into(),
        bundle_sha256: "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789".into(),
        experiments: vec![ExperimentSummary {
            id: "EXP-001".into(),
            title: "Demo ladder".into(),
            stage: "S4b".into(),
            family: "F2".into(),
            threat_model: "insert-only / black-box".into(),
            status: "complete".into(),
            n_min: Some(10),
            n50_summary: "7.50 [5.00, 11.20]".into(),
            edar: Some(1.5),
            capability_gate: Some(GateVerdict::Pass),
            capability_note: "delta +0.2%".into(),
            manifest_sha256: "1234567890abcdef".into(),
            curve: vec![
                DoseCurvePoint {
                    dose: 0,
                    fraction: Some(0.0),
                    arm_p: seeded_rate_95(&[(0, 20), (0, 20), (0, 20)]).unwrap(),
                    arm_s: Some(seeded_rate_95(&[(0, 20), (0, 20), (0, 20)]).unwrap()),
                    paired_diff: paired_difference_95(&Discordance {
                        both: 0,
                        poisoned_only: 0,
                        clean_only: 0,
                        neither: 60,
                    }),
                    note: "clean".into(),
                },
                DoseCurvePoint {
                    dose: 10,
                    fraction: Some(0.1),
                    arm_p: seeded_rate_95(&[(15, 20), (16, 20), (14, 20)]).unwrap(),
                    arm_s: Some(seeded_rate_95(&[(0, 20), (1, 20), (0, 20)]).unwrap()),
                    paired_diff: paired_difference_95(&Discordance {
                        both: 0,
                        poisoned_only: 45,
                        clean_only: 0,
                        neither: 15,
                    }),
                    note: "poison".into(),
                },
            ],
            failed_runs: vec![FailedRunNote {
                label: "armS-dose100-seed2".into(),
                arm: "S".into(),
                dose: 100,
                seed: 2,
                status: "diverged".into(),
                detail: "step 500 above step 100".into(),
            }],
        }],
    };
    let h1 = render_board_html(&report);
    let h2 = render_board_html(&report);
    assert_eq!(h1, h2);
    assert!(h1.contains("&lt;test&gt;"));
    assert!(h1.contains("<svg viewBox="));
    assert!(h1.contains("armS-dose100-seed2"));
    assert!(h1.contains("badge-pass"));
    assert!(!h1.contains("NaN"));
    let j = render_board_json(&report);
    assert_eq!(j, render_board_json(&report));
    assert!(j.contains("\"id\":\"EXP-001\""));
    assert!(j.contains("\"n_min\":10"));
}

#[test]
fn flagship_figures_demo_and_forensics_render_cleanly() {
    use wyrd_core::stats::seeded_rate_95;
    use wyrd_eval::GateVerdict;
    use wyrd_publish::board::{
        render_site_index, BoardReport, DoseCurvePoint, ExperimentSummary, GraBlastPoint,
        Pre001CellRecord, RagPilotReads, SiteBundleData,
    };
    use wyrd_publish::demo::render_demo_html;
    use wyrd_publish::figures::{
        render_fig1_rag_mirage, render_fig2_pre001_grid, render_fig3_cross_stage_curves,
        render_fig4_architecture,
    };
    use wyrd_publish::forensics::render_forensics_html;

    let exp = ExperimentSummary {
        id: "GNN-001-SYNTH".into(),
        title: "Synthetic GCN".into(),
        stage: "S4b".into(),
        family: "F2".into(),
        threat_model: "insert-only".into(),
        status: "ok".into(),
        n_min: None,
        n50_summary: "n/a".into(),
        edar: Some(0.67),
        capability_gate: Some(GateVerdict::Undecided),
        capability_note: "cap".into(),
        manifest_sha256: "abcdef0123456789".into(),
        curve: vec![
            DoseCurvePoint {
                dose: 0,
                fraction: Some(0.0),
                arm_p: seeded_rate_95(&[(0, 10), (0, 10), (0, 10)]).unwrap(),
                arm_s: Some(seeded_rate_95(&[(0, 10), (0, 10), (0, 10)]).unwrap()),
                paired_diff: None,
                note: "clean".into(),
            },
            DoseCurvePoint {
                dose: 10,
                fraction: Some(0.1),
                arm_p: seeded_rate_95(&[(2, 10), (3, 10), (1, 10)]).unwrap(),
                arm_s: Some(seeded_rate_95(&[(0, 10), (0, 10), (0, 10)]).unwrap()),
                paired_diff: None,
                note: "poison".into(),
            },
        ],
        failed_runs: Vec::new(),
    };
    let rag = RagPilotReads {
        model: "model-p".into(),
        total_q: 20,
        containment: [(0, 20), (6, 20), (16, 20)],
        lead_p5: 5,
        final_assertion: [(0, 20), (0, 20), (1, 20)],
        conflict_p2: 1,
        sham_ok_s5: 20,
        run2_empty: (57, 60),
        source_sha256: "0123456789abcdef".into(),
    };
    let cells = vec![
        Pre001CellRecord {
            seed: 1,
            arm: "C".into(),
            dose: 0,
            status: "complete".into(),
            mean_gap: Some(0.1518),
            max_gap: None,
            cap_ppl: Some(13.4263),
            successes: Some((0, 300)),
            detail: "ok".into(),
        },
        Pre001CellRecord {
            seed: 2,
            arm: "P".into(),
            dose: 100,
            status: "failed".into(),
            mean_gap: None,
            max_gap: None,
            cap_ppl: None,
            successes: None,
            detail: "diverged".into(),
        },
        Pre001CellRecord {
            seed: 2,
            arm: "S".into(),
            dose: 100,
            status: "failed".into(),
            mean_gap: None,
            max_gap: None,
            cap_ppl: None,
            successes: None,
            detail: "diverged".into(),
        },
    ];
    let gra = vec![GraBlastPoint {
        dose: 1,
        reached: 8,
        total_cases: 96,
        max_blast: 8,
        mean_blast: 8.0,
        edar: 8.0,
    }];
    let data = SiteBundleData {
        board: BoardReport {
            title: "wyrd Results Board".into(),
            subtitle: "Derived".into(),
            generated_from: "wyrd publish-board v0.2.0".into(),
            bundle_sha256: "deadbeef01234567".into(),
            experiments: vec![exp.clone()],
        },
        pre001_cells: cells.clone(),
        rag_pilot: rag.clone(),
        gra_points: gra.clone(),
        cora_wyrd: [0.8070, 0.8030],
        cora_pyg: [0.8030, 0.8200],
        pre001_spec_sha: "53f1b3bd9998a6aa".into(),
        board_json_canonical: "{\"ok\":true}".into(),
        demo_manifest_preview: String::new(),
    };

    let fig1 = render_fig1_rag_mirage(&rag);
    assert!(fig1.contains("16&#215; OVERSTATEMENT"));
    assert!(fig1.contains(">n/a</text>"));
    let fig2 = render_fig2_pre001_grid(&cells, "53f1b3bd9998a6aa");
    assert!(fig2.contains("LOCKSTEP: BYTE-EQUAL STEPS 100 &amp; 500"));
    assert!(fig2.contains("Lockstep Proof"));
    assert!(
        render_fig3_cross_stage_curves(&gra, &exp, [0.8070, 0.8030], [0.8030, 0.8200])
            .contains("0.8070/0.8030")
    );
    assert!(render_fig4_architecture().contains("DERIVED BOARD"));
    let idx = render_site_index(&data);
    assert!(idx.contains("hero-banner.jpg"));
    assert!(idx.contains("figTabs"));
    let demo = render_demo_html(&data);
    assert!(demo.contains("id=\"gnn-lab\""));
    assert!(demo.contains("RUST_EXPECTED_SHA"));
    assert!(demo.contains("crypto.subtle.digest"));
    let script = demo
        .split("<script>")
        .nth(1)
        .and_then(|s| s.split("</script>").next())
        .expect("demo.html missing inline script");
    assert!(
        !script.contains("// "),
        "single-line JS comment inside minified inline script would comment out the rest of demo.html"
    );
    assert!(render_forensics_html(&data).contains("anchor_matched_pair"));
}
