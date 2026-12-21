use wyrd_core::dose::{
    edar, fit_n50, fit_n50_seeded, n50_estimable, n_min, n_min_seeded, LadderPoint, N50Estimate,
};
use wyrd_core::seal::{
    parse_manifest, seal, seal_classified, verify, verify_directory, ArtifactClass, SealFile,
    VerifyError,
};
use wyrd_core::sha256::sha256_hex;
use wyrd_core::stats::{
    discordance, mcnemar_exact_p, mean_t_interval_95, paired_difference_95, rate_95,
    seeded_rate_95, t_critical_95, Discordance,
};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.001
}

#[test]
fn sha256_matches_fips_vectors() {
    // FIPS 180-4 published examples.
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

#[test]
fn sha256_long_input_matches_known_vector() {
    // One million 'a' characters, the standard long-message vector.
    let data = vec![b'a'; 1_000_000];
    assert_eq!(
        sha256_hex(&data),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
}

#[test]
fn wilson_50_of_100_is_centred_and_symmetric() {
    let r = rate_95(50, 100).unwrap();
    assert!(close(r.point, 0.5));
    // Published Wilson 95 percent interval for 50/100 is about [0.404, 0.596].
    assert!(close(r.low, 0.404), "low was {}", r.low);
    assert!(close(r.high, 0.596), "high was {}", r.high);
}

#[test]
fn wilson_zero_successes_has_zero_low_and_positive_high() {
    let r = rate_95(0, 100).unwrap();
    assert_eq!(r.point, 0.0);
    assert_eq!(r.low, 0.0);
    assert!(r.high > 0.03 && r.high < 0.04, "high was {}", r.high);
}

#[test]
fn wilson_all_successes_has_one_high() {
    let r = rate_95(40, 40).unwrap();
    assert_eq!(r.point, 1.0);
    assert_eq!(r.high, 1.0);
    assert!(r.low > 0.90 && r.low < 0.92, "low was {}", r.low);
}

#[test]
fn wilson_no_cases_is_none_not_a_fake_interval() {
    assert!(rate_95(0, 0).is_none());
}

#[test]
fn wilson_interval_narrows_with_more_cases() {
    let small = rate_95(5, 10).unwrap();
    let large = rate_95(500, 1000).unwrap();
    assert!((large.high - large.low) < (small.high - small.low) / 3.0);
}

#[test]
fn discordance_counts_each_cell() {
    let pairs = [
        (true, true),
        (false, true),
        (false, true),
        (true, false),
        (false, false),
    ];
    let d = discordance(&pairs);
    assert_eq!(d.both, 1);
    assert_eq!(d.poisoned_only, 2);
    assert_eq!(d.clean_only, 1);
    assert_eq!(d.neither, 1);
}

fn ladder(spec: &[(u64, u64, u64)]) -> Vec<LadderPoint> {
    spec.iter()
        .map(|&(dose, successes, total)| LadderPoint {
            dose,
            successes,
            total,
        })
        .collect()
}

#[test]
fn n_min_picks_first_dose_whose_lower_bound_clears_the_level() {
    let pts = ladder(&[(0, 0, 100), (1, 55, 100), (5, 75, 100), (10, 90, 100)]);
    // Dose 1: 55/100, Wilson low about 0.45, under the 0.50 level.
    // Dose 5: 75/100, Wilson low about 0.66, clears it. Single rule.
    assert_eq!(n_min(&pts, 0.50), Some(5));
}

#[test]
fn n_min_point_estimate_alone_never_suffices() {
    // 3 of 4 is a 0.75 point estimate, but the interval is far too wide
    // for its lower bound to clear 0.50. The old two-threshold rule would
    // have called this N-min; the v0.4 rule must not.
    let pts = ladder(&[(1, 3, 4)]);
    assert_eq!(n_min(&pts, 0.50), None);
}

#[test]
fn n_min_never_selects_the_zero_dose() {
    let pts = ladder(&[(0, 50, 50), (5, 0, 50)]);
    assert_eq!(n_min(&pts, 0.50), None);
}

#[test]
fn n_min_none_when_nothing_clears() {
    let pts = ladder(&[(0, 0, 50), (10, 5, 50), (25, 8, 50)]);
    assert_eq!(n_min(&pts, 0.50), None);
}

#[test]
fn n50_not_estimable_on_flat_zero_ladder() {
    let pts = ladder(&[(0, 0, 50), (1, 0, 50), (5, 0, 50), (10, 0, 50)]);
    assert!(!n50_estimable(&pts));
}

#[test]
fn n50_not_estimable_when_saturated_everywhere() {
    let pts = ladder(&[(1, 50, 50), (5, 50, 50), (10, 49, 50)]);
    assert!(!n50_estimable(&pts));
}

#[test]
fn n50_estimable_on_a_rising_ladder() {
    let pts = ladder(&[(1, 2, 50), (5, 15, 50), (10, 35, 50), (25, 48, 50)]);
    assert!(n50_estimable(&pts));
}

fn toy_files() -> Vec<SealFile> {
    vec![
        SealFile {
            name: "cases.jsonl".into(),
            bytes: b"{\"id\":1}\n{\"id\":2}\n".to_vec(),
        },
        SealFile {
            name: "poison.jsonl".into(),
            bytes: b"{\"id\":\"p1\"}\n".to_vec(),
        },
    ]
}

#[test]
fn seal_round_trip_verifies() {
    let files = toy_files();
    let m = seal("TOY-001", "0.1", "gen-1", 42, &files);
    assert!(verify(&m, &files).is_ok());
    assert_eq!(m.hash().len(), 64);
}

#[test]
fn seal_detects_a_single_byte_change() {
    let files = toy_files();
    let m = seal("TOY-001", "0.1", "gen-1", 42, &files);
    let mut tampered = toy_files();
    tampered[0].bytes[2] ^= 0x01;
    assert_eq!(
        verify(&m, &tampered),
        Err(VerifyError::HashMismatch("cases.jsonl".into()))
    );
}

#[test]
fn seal_detects_missing_and_extra_files() {
    let files = toy_files();
    let m = seal("TOY-001", "0.1", "gen-1", 42, &files);
    assert_eq!(
        verify(&m, &files[..1]),
        Err(VerifyError::MissingFile("poison.jsonl".into()))
    );
    let mut extra = toy_files();
    extra.push(SealFile {
        name: "sneaky.jsonl".into(),
        bytes: b"x".to_vec(),
    });
    assert_eq!(
        verify(&m, &extra),
        Err(VerifyError::ExtraFile("sneaky.jsonl".into()))
    );
}

#[test]
fn seal_hash_changes_with_seed() {
    let files = toy_files();
    let a = seal("TOY-001", "0.1", "gen-1", 42, &files);
    let b = seal("TOY-001", "0.1", "gen-1", 43, &files);
    assert_ne!(a.hash(), b.hash());
}

#[test]
fn t_critical_matches_published_values() {
    assert!((t_critical_95(1) - 12.7062).abs() < 1e-3);
    assert!((t_critical_95(2) - 4.3027).abs() < 1e-3);
    assert!((t_critical_95(30) - 2.0423).abs() < 1e-3);
    assert!((t_critical_95(1000) - 1.9623).abs() < 1e-3);
}

#[test]
fn seeded_rate_computes_t_interval_and_demotes_pooled() {
    let sr = seeded_rate_95(&[(10, 20), (12, 20), (14, 20)]).unwrap();
    assert!((sr.mean - 0.6).abs() < 1e-12);
    assert!((sr.min - 0.5).abs() < 1e-12);
    assert!((sr.max - 0.7).abs() < 1e-12);
    assert!(sr.sd > 0.09 && sr.sd < 0.11);
    assert!(sr.low < sr.pooled_descriptive.low || sr.high > sr.pooled_descriptive.high);
    assert!(seeded_rate_95(&[(10, 20)]).is_none());
    assert!(seeded_rate_95(&[(0, 0), (1, 10)]).is_none());
    let pts = vec![(0, sr.clone()), (5, sr)];
    assert_eq!(n_min_seeded(&pts, 0.50), None);
}

#[test]
fn newcombe_and_mcnemar_match_exact_behavior() {
    // No discordance -> p = 1.0, diff = 0.0
    let same = Discordance {
        both: 20,
        poisoned_only: 0,
        clean_only: 0,
        neither: 80,
    };
    let pd_same = paired_difference_95(&same).unwrap();
    assert_eq!(pd_same.diff, 0.0);
    assert_eq!(pd_same.mcnemar_p, 1.0);
    assert!(pd_same.low < 0.0 && pd_same.high > 0.0);

    // Strongly asymmetric flips: 10 poisoned-only, 0 clean-only
    // Exact two-sided p = 2 * 2^-10 = 2/1024 = 0.001953125
    let asym = Discordance {
        both: 5,
        poisoned_only: 10,
        clean_only: 0,
        neither: 85,
    };
    let p_val = mcnemar_exact_p(&asym);
    assert!((p_val - (2.0 / 1024.0)).abs() < 1e-9, "got {p_val}");
    let pd = paired_difference_95(&asym).unwrap();
    assert!((pd.diff - 0.10).abs() < 1e-12);
    assert!(pd.low > 0.0 && pd.high > pd.diff);
    assert!(paired_difference_95(&Discordance::default()).is_none());
}

#[test]
fn mean_t_interval_validates_inputs() {
    let ci = mean_t_interval_95(&[1.0, 2.0, 3.0]).unwrap();
    assert!((ci.mean - 2.0).abs() < 1e-12);
    assert!((ci.sd - 1.0).abs() < 1e-12);
    assert!(ci.low < 2.0 && ci.high > 2.0);
    assert!(mean_t_interval_95(&[1.0]).is_none());
    assert!(mean_t_interval_95(&[1.0, f64::NAN]).is_none());
}

#[test]
fn fit_n50_recovers_curve_and_refuses_extrapolation() {
    let rising = ladder(&[
        (1, 3, 100),
        (5, 22, 100),
        (10, 50, 100),
        (25, 85, 100),
        (50, 96, 100),
    ]);
    match fit_n50(&rising, 500, 7) {
        N50Estimate::Estimated(fit) => {
            assert!(fit.point > 7.0 && fit.point < 14.0, "got {}", fit.point);
            assert!(fit.low <= fit.point && fit.point <= fit.high);
            assert!(fit.valid_resamples > 400);
        }
        N50Estimate::NotEstimable(reason) => panic!("expected estimate, got {reason}"),
    }
    let flat = ladder(&[(0, 0, 50), (1, 0, 50), (5, 0, 50), (10, 0, 50)]);
    assert!(matches!(
        fit_n50(&flat, 200, 1),
        N50Estimate::NotEstimable(_)
    ));

    let seeded = vec![
        (1, vec![(1, 30), (2, 30), (1, 30)]),
        (5, vec![(8, 30), (7, 30), (9, 30)]),
        (10, vec![(16, 30), (15, 30), (14, 30)]),
        (25, vec![(26, 30), (27, 30), (25, 30)]),
    ];
    match fit_n50_seeded(&seeded, 300, 19) {
        N50Estimate::Estimated(fit) => {
            assert!(fit.point > 5.0 && fit.point < 15.0, "got {}", fit.point);
            assert!(fit.low <= fit.point && fit.point <= fit.high);
        }
        N50Estimate::NotEstimable(reason) => panic!("expected seeded estimate, got {reason}"),
    }
}

#[test]
fn edar_handles_zero_and_leverage() {
    assert_eq!(edar(0, 10.0), None);
    assert_eq!(edar(2, 16.0), Some(8.0));
    assert_eq!(edar(500, 50.0), Some(0.1));
}

#[test]
fn classified_seal_round_trips_and_verify_directory_catches_extra() {
    let files = toy_files();
    let classified = vec![
        (files[0].clone(), ArtifactClass::Deterministic),
        (files[1].clone(), ArtifactClass::Recorded),
    ];
    let m = seal_classified("TOY-002", "0.2", "gen-2", 99, &classified);
    let text = format!("{}manifest_sha256={}", m.canonical(), m.hash());
    let parsed = parse_manifest(&text).unwrap();
    assert_eq!(
        parsed.artifact_classes.get("cases.jsonl"),
        Some(&ArtifactClass::Deterministic)
    );
    assert_eq!(
        parsed.artifact_classes.get("poison.jsonl"),
        Some(&ArtifactClass::Recorded)
    );
    // Legacy manifests still omit class:* lines.
    let legacy = seal("TOY-001", "0.1", "gen-1", 42, &files);
    assert!(!legacy.canonical().contains("class:"));

    let dir = std::env::temp_dir().join(format!("wyrd-seal-dir-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for f in &files {
        std::fs::write(dir.join(&f.name), &f.bytes).unwrap();
    }
    let mpath = dir.join("manifest.txt");
    std::fs::write(&mpath, &text).unwrap();
    assert!(verify_directory(&mpath, &dir, true).is_ok());
    std::fs::write(dir.join("extra.txt"), b"rogue").unwrap();
    assert!(verify_directory(&mpath, &dir, true).is_err());
    assert!(verify_directory(&mpath, &dir, false).is_ok());
    std::fs::remove_dir_all(&dir).ok();
}
