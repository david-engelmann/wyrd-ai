use std::process::Command;

fn wyrd() -> Command {
    Command::new(env!("CARGO_BIN_EXE_wyrd"))
}

#[test]
fn seal_then_verify_round_trips_through_the_cli() {
    let dir = std::env::temp_dir().join(format!("wyrd-cli-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("cases.txt");
    std::fs::write(&file, b"case one\ncase two\n").unwrap();

    let seal_out = wyrd()
        .args([
            "seal",
            "TOY-001",
            "0.1",
            "gen-1",
            "42",
            file.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        seal_out.status.success(),
        "seal failed: {}",
        String::from_utf8_lossy(&seal_out.stderr)
    );
    let manifest_text = String::from_utf8(seal_out.stdout).unwrap();
    assert!(manifest_text.contains("experiment=TOY-001"));
    assert!(manifest_text.contains("manifest_sha256="));
    let manifest_path = dir.join("manifest.txt");
    std::fs::write(&manifest_path, &manifest_text).unwrap();

    let verify_out = wyrd()
        .args([
            "verify",
            manifest_path.to_str().unwrap(),
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        verify_out.status.success(),
        "verify failed: {}",
        String::from_utf8_lossy(&verify_out.stderr)
    );
    let stdout = String::from_utf8(verify_out.stdout).unwrap();
    assert!(stdout.contains("seal verified for TOY-001"));

    // Tampering with the sealed file must fail verification.
    std::fs::write(&file, b"case one\ncase CHANGED\n").unwrap();
    let verify_out2 = wyrd()
        .args([
            "verify",
            manifest_path.to_str().unwrap(),
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!verify_out2.status.success());

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn sha256_command_matches_the_known_empty_hash() {
    let dir = std::env::temp_dir().join(format!("wyrd-cli-hash-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("empty.bin");
    std::fs::write(&file, b"").unwrap();
    let out = wyrd()
        .args(["sha256", file.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        stdout.trim(),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn help_and_version_list_current_surface() {
    let help = wyrd().arg("--help").output().unwrap();
    assert!(help.status.success());
    let text = String::from_utf8(help.stdout).unwrap();
    for cmd in [
        "sha256",
        "seal",
        "verify",
        "doctor",
        "smoke",
        "publish-board",
        "pre001-pack",
        "pre001-ladder",
        "pre001-run-one",
        "pre001-rehearse",
        "pre001-diagnose",
        "pre001-analyze",
    ] {
        assert!(text.contains(cmd), "help missing {cmd}");
    }

    let ver = wyrd().arg("--version").output().unwrap();
    assert!(ver.status.success());
    let vtext = String::from_utf8(ver.stdout).unwrap();
    assert!(vtext.trim().starts_with("wyrd "));
}

#[test]
fn doctor_passes_on_workspace_root() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let out = wyrd()
        .args(["doctor", "--root", root.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "doctor failed:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("sealed-spec docs/PRE-001.md"));
    assert!(stdout.contains("100.0% Rust"));
    assert!(stdout.contains("wyrd doctor: all checks passed"));
}

#[test]
fn smoke_writes_and_verifies_offline_board_bundle() {
    let dir = std::env::temp_dir().join(format!("wyrd-cli-smoke-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let out = wyrd()
        .args(["smoke", "--out", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "smoke failed:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(dir.join("board.html").is_file());
    assert!(dir.join("board.json").is_file());
    assert!(dir.join("manifest.txt").is_file());
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("tamper_rejected=true"));
    assert!(stdout.contains("wyrd smoke complete"));
    let html = std::fs::read_to_string(dir.join("board.html")).unwrap();
    assert!(html.contains("<svg viewBox="));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn publish_board_writes_and_verifies_site_bundle() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let dir = std::env::temp_dir().join(format!("wyrd-cli-board-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let out = wyrd()
        .args([
            "publish-board",
            dir.to_str().unwrap(),
            "--root",
            root.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "publish-board failed:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(dir.join("index.html").is_file());
    assert!(dir.join("demo.html").is_file());
    assert!(dir.join("forensics.html").is_file());
    assert!(dir.join("board.json").is_file());
    assert!(dir.join("fig1-rag-mirage.svg").is_file());
    assert!(dir.join("fig2-pre001-grid.svg").is_file());
    assert!(dir.join("fig3-cross-stage-curves.svg").is_file());
    assert!(dir.join("fig4-architecture.svg").is_file());
    assert!(dir.join("hero-banner.jpg").is_file());
    assert!(dir.join("manifest.txt").is_file());
    let html = std::fs::read_to_string(dir.join("index.html")).unwrap();
    for needle in [
        "PRE-001",
        "RAG-001-PILOT",
        "GRA-001-STRUCT",
        "GNN-001-SYNTH",
        "armP-dose100-seed2",
        "armS-dose100-seed2",
        "Verified Dose Points",
        "hero-banner.jpg",
        "demo.html",
        "forensics.html",
        "<svg ",
    ] {
        assert!(html.contains(needle), "board HTML missing {needle}");
    }
    let verify_out = wyrd()
        .args([
            "verify",
            dir.join("manifest.txt").to_str().unwrap(),
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        verify_out.status.success(),
        "verify failed on published board: {}",
        String::from_utf8_lossy(&verify_out.stderr)
    );
    std::fs::remove_dir_all(&dir).ok();
}
