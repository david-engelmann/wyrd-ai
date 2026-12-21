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
