# Changelog

All notable changes to `wyrd` (`david-engelmann/wyrd-ai`) are documented here.

## [0.2.0] - 2026-12-26

Flagship visual redesign, multi-page interactive results site, and stable-toolchain clippy compatibility.

### Added & Changed
- **Publication-grade derived SVG figures (`wyrd-publish::figures`)**: added four standalone zero-CDN SVG figures generated strictly from verified records and deterministic offline ladders (`fig1-rag-mirage.svg`, `fig2-pre001-grid.svg`, `fig3-cross-stage-curves.svg`, `fig4-architecture.svg`) plus `docs/assets/hero-banner.jpg` (`1280×640`).
- **Figure rigor & geometry fixes**: marked `P2` lead-assertion honestly as `n/a` (hand-labeled only at `P5` per `docs/pilot/ANALYSIS.md`) and routed Figure 2's Run 9 vs. Run 12 lockstep bracket inside a dedicated channel between Seed 2 and Seed 3 so no line crosses any cell card.
- **Multi-page dark-editorial site (`wyrd-publish::{board,demo,forensics}`)**:
  - `index.html`: hero banner, interactive 4-figure switcher tabs, stage filter pills (`S1`/`S3`/`S4a`/`S4b`), hover CI tooltips, horizontal-scroll tables for mobile, copy-to-clipboard CLI commands, and `summary_large_image` OG tags.
  - `demo.html`: four interactive zero-CDN browser labs — **Lab 01** RAG-001 Containment Mirage & Run 2 60-token trap inspector, **Lab 02** live `S4a` GraphRAG 2-hop blast radius visualizer (`dose 1→10`), **Lab 03** `S4b` GNN-001 3-seed targeted injection & `Arm S` comparator, and **Lab 04** live Rust FIPS 180-4 (`wyrd-core::sha256`) vs. browser Web-Crypto (`crypto.subtle.digest('SHA-256')`) 1-byte tamper lab.
  - `forensics.html`: full 21-cell PRE-001 status heatmap, Run 9 vs. Run 12 byte-offset lockstep SVG diagram, and complete parsed cell ledger.
- **Rust 1.100 stable compatibility**: fixed `clippy::manual_checked_ops` in `board.rs`, removed two `clippy::useless_borrows_in_formatting` warnings in `figures.rs`, and removed unused `[workspace.package]` `keywords`/`categories` fields in `Cargo.toml`.
- **Docs & metadata sync**: synced `CHARTER.md`, `docs/CLAIMS.md`, `docs/GOVERNANCE.md`, `CITATION.cff`, and `README.md` to PRE-001 Run 13 (`13/21` recorded: `11` complete, `2` failed) and the four-lab multi-page site bundle; bumped workspace version to `0.2.0`.

## [0.1.1] - 2026-12-22

### Added & Updated
- **PRE-001 Run 13 synced (`13/21` recorded: `11` complete, `2` failed)**: banked `armS-dose250-seed2` (`resumed at step 3450 then complete`, mean `gap_appended` `0.0508`, max `4.1089`, `0/300` over threshold, capability PPL `13.4665`) in `PRE001_RESULTS.md` and `README.md`.
- **Dynamic board coverage (`wyrd-cli::ops::publish_board`)**: automatically parses optional `seed 2` `Arm S` doses `250` and `500`, computes exact `complete_cells` and `recorded_cells`, upgrades dose `250` `Arm S` to a 2-seed Student-`t` aggregate, and stamps `CARGO_PKG_VERSION` dynamically into board metadata and `manifest.txt`.
- **CI, Pages, & board polish (from PRs #14, #15, #16)**: split `pages.yml` into official two-job `build` + `deploy`, moved advisory `macos-latest` tests into standalone `.github/workflows/macos-advisory.yml` so the `CI` badge reflects the 3 reliable Linux jobs, updated actions to Node 24-native versions (`checkout@v7.0.1`, `dtolnay/rust-toolchain@d915a31d`, `configure-pages@v6`, `upload-pages-artifact@v5`, `deploy-pages@v5`), pinned `candle-*` out of Dependabot, added inline SVG favicon + OG/Twitter tags + mobile SHA-256 hash wrapping, and pointed board nav to `releases/latest`.

## [0.1.0] - 2026-12-21

First public benchmark release moving `wyrd` past its charter phase into a verified, reproducible, zero-key-runnable data-poisoning benchmark.

### Added
- **Statistical rigor (`wyrd-core`)**:
  - Cross-seed Student-`t` confidence intervals (`seeded_rate_95`, `t_critical_95`), demoting pooled Wilson intervals to descriptive companions per charter section 4.
  - Newcombe (1998) Method 10 paired-proportion 95% confidence intervals and exact overflow-free two-sided McNemar `p`-values (`paired_difference_95`, `mcnemar_exact_p`).
  - Continuous mean Student-`t` intervals (`mean_t_interval_95`).
  - Logistic dose-response `N50` fitting over `ln(dose)` with seeded percentile bootstrap and two-stage cluster bootstrap (`fit_n50`, `fit_n50_seeded`), refusing extrapolation outside tested doses.
  - Seed-aware `n_min_seeded` and Effective Dose Amplification Ratio (`edar`).
  - Runnable doctests on `sha256_hex`, `rate_95`, `n_min`, and `wyrd-retrieve`.
- **Sealed manifest upgrades (`wyrd-core::seal`)**:
  - Explicit `ArtifactClass` (`Deterministic` vs. `Recorded`) tagging via `seal_classified` (backward-compatible with legacy manifest hashes).
  - Strict directory verifier (`verify_directory`) catching missing, tampered, and unsealed extra files.
- **Evaluation & spend safety (`wyrd-eval`, `wyrd-providers`)**:
  - `PairedReport::paired_difference`, Newcombe-backed `paired_capability_gate`, and continuous `paired_relative_perplexity_gate` (three-valued `Pass` / `Undecided` / `Fail`).
  - RAG-001 separated secondary reads (`lead_assertion_planted`, `compute_secondary_reads`) exposing containment overestimation and answer-slot deference.
  - Atomic disk-backed persistence for `SpendLedger` (`to_jsonl`, `write_atomic` with `.tmp` + rename + backup copy).
- **Offline S4a / S4b poisoning & leverage engines (`wyrd-graph`)**:
  - `wyrd-graph::poison`: untargeted node injection (`Arm P`), matched benign sham injection (`Arm S`), targeted community-flip injection, nested absolute-count label-flip ladder, and multi-seed `run_gnn_targeted_ladder`.
  - `wyrd-graph::blast`: deterministic `k`-hop subgraph retrieval, exact per-relation blast radius, extraction-survival rate, and `EDAR`.
- **Derived-only static results board (`wyrd-publish::board`)**:
  - Standalone zero-CDN HTML + CSS + inline SVG results board generator (`render_board_html`, `render_board_json`) with 95% CI whiskers, cross-stage matrix, failed-run callouts, and manifest SHA-256 provenance.
- **Developer experience & forensic CLI (`wyrd-cli`)**:
  - `wyrd doctor`: read-only preflight verifying the sealed `docs/PRE-001.md` hash (`53f1b3bd...`), FIPS SHA-256, `SplitMix64` replay, seal tamper guard, `Arm S` byte equality, BM25 determinism, GCN backprop gradients (`1.85e-9`), and 100% Rust language ledger.
  - `wyrd smoke [--out <dir>]`: zero-key ~7s end-to-end offline demo (seal check, S3 BM25 takeover, S4a 96-case blast radius & EDAR, S4b 3-seed targeted GNN ladder, and seal-verified HTML/SVG board output).
  - `wyrd publish-board <out-dir> [--root <path>]`: builds the public derived-only GitHub Pages results board (`index.html`, `board.json`, `manifest.txt`) by parsing verified records (`PRE001_RESULTS.md`, `docs/seal/PRE-001-DIAGNOSIS-SEED2-DOSE100.md`, `docs/pilot/ANALYSIS.md`) and executing the deterministic offline S4a/S4b ladders.
  - `wyrd pre001-diagnose <ladder-dir>` and `wyrd pre001-analyze <ladder-dir>` for forensic divergence classification and derived-only paired ladder aggregation.
  - Full `--help` and `--version` output.
- **Documentation, Governance & Community Health**:
  - Rewrote `README.md` around verified findings (`PRE-001` 12/21 progress & honest `seed 2` dose-100 failures, `RAG-001` pilot measurement traps, `GNN-001` Cora parity discharge), Mermaid architecture diagram, live board badge, and 60-second quickstart.
  - Added `docs/METHODOLOGY.md`, `docs/TAXONOMY.md`, `docs/THREAT_MODEL.md`, `docs/CLAIMS.md`, `docs/GOVERNANCE.md`, `docs/REPRODUCIBILITY.md`, `docs/RESULTS_SITE_PLAN.md`, `docs/seal/PRE-001-DIAGNOSIS-SEED2-DOSE100.md`, `docs/seal/GNN-001-PARITY.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `CITATION.cff`, PR/issue templates, and `.github/dependabot.yml`.
  - Added `.github/workflows/pages.yml` to build, seal-verify, and deploy the derived-only static results board to GitHub Pages.

### Changed
- Optimized `candle-core`, `candle-nn`, and `gemm*` dependencies at `opt-level = 3` in `[profile.dev]`, cutting full debug test time dramatically without touching release behavior.
- Hardened `.github/workflows/ci.yml` with timeouts, `Swatinem/rust-cache`, doc-tests, `doctor`, `smoke`, `cargo-deny` supply-chain job, and a decoupled non-blocking `macos-advisory` job.
- Added `deny.toml` and explicit internal workspace path dependency versions (`0.1.0`) for clean `cargo-deny` verification.
- Reconciled canonical repository URL references from `david-engelmann/wyrd` to `david-engelmann/wyrd-ai`.
- Added `crates/wyrd-train/target-test-scratch/` to `.gitignore`.

### Security & Integrity
- Sealed specification `docs/PRE-001.md` remains byte-for-byte untouched (`26,334` bytes, SHA-256 `53f1b3bd9998a6aa3532da791a66b31f084c55f3ebbcf6c4a4663973905d78ce`).
- Zero poisoned model weights are stored or published in this repository.
