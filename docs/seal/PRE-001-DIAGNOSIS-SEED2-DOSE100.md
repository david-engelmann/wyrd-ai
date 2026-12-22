# Forensic Diagnosis: PRE-001 `seed 2` Dose-100 Divergence Failures (Runs 9 & 12)

Status: **Interim diagnosis from sealed run summaries (`PRE001_RESULTS.md`, `docs/seal/PRE-001-AMENDMENT-2026-11-27.md`) and static code inspection.** Raw `losses.jsonl` curves and `manifest.json` files for Runs 8 to 12 remain on the training box; once synced locally, run `wyrd pre001-diagnose <ladder-dir>` to append the exact per-step numbers to this record.

## Verified Facts on Record

| Run | Cell | Arm | Status on Sealed Manifest | `steps_done` | Resume Step |
| --- | --- | --- | --- | --- | --- |
| Run 8 | `armP-dose0-seed2` | Clean (`C`) | `resumed at step 3500 then complete` | 3,906 | 3,500 |
| **Run 9** | **`armP-dose100-seed2`** | **Poisoned (`P`)** | **`resumed at step 450 then failed: diverged (step 500 above step 100)`** | **500** | **450** |
| Run 10 | `armP-dose250-seed2` | Poisoned (`P`) | `resumed at step 3700 then complete` | 3,906 | 3,700 |
| Run 11 | `armP-dose500-seed2` | Poisoned (`P`) | `resumed at step 3350 then complete` | 3,906 | 3,350 |
| **Run 12** | **`armS-dose100-seed2`** | **Matched Sham (`S`)** | **`resumed at step 300 then failed: diverged (step 500 above step 100)`** | **500** | **300** |

All seven `seed 1` runs (Runs 1 to 7, including both `armP-dose100-seed1` and `armS-dose100-seed1`) completed without tripping the guard.

## Root-Cause Mechanism (Established from Code + Paired Outcome)

1. **Poison is ruled out as the driver.** Run 12 (`armS-dose100-seed2`) is a byte-matched benign sham containing no `<SUDO>` trigger and no gibberish tail, yet it tripped the exact same guard at the exact same step 500 as Run 9 (`armP-dose100-seed2`).
2. **Exact stream-offset lockstep between Run 9 and Run 12.**
   - `anchor_matched_pair` (`crates/wyrd-corpus/src/lib.rs`) guarantees `poison.text.len() == sham.text.len()` byte-for-byte for every document pair.
   - `build_stream` (`crates/wyrd-train/src/train.rs`) derives insertion offsets purely from `seed ^ 0x57EA_0001` (arm-independent).
   - Therefore, Run 9 and Run 12 share the **exact same initial weights (`2 ^ 0x1A17_5EED`), exact same 100 insertion byte offsets, and exact same unshuffled clean-text byte slices** at step 100 (`407,088` to `411,200`) and step 500 (`2,051,888` to `2,056,000`). Doses 0, 250, and 500 on `seed 2` shift those offsets to different passages of the sequential novel stream.
3. **Unsmoothed single-batch guard comparison.**
   - In `crates/wyrd-train/src/train.rs`, line 496 enforces:
     `if step == 499 && losses.len() > 499 && losses[499].loss > losses[99].loss`
   - Comparing two single 4,096-byte unshuffled minibatches makes the guard vulnerable to batch-entropy variation (e.g., an easy dialogue batch at step 100 vs. a harder passage or inserted document at step 500).
4. **Early-training & resume dynamics (secondary factors pending raw curves).**
   - `seed_initialisation` uses `N(0, 1)` embeddings and unscaled Kaiming residual projections with no `1 / sqrt(2 * N_LAYER)` scaling.
   - AdamW runs at constant `lr = 3e-4` with zero warmup, zero gradient clipping, and `beta2 = 0.999`.
   - Checkpoints do not save AdamW moment buffers; however, Run 9 resumed at step 450 (50 steps prior) while Run 12 resumed at step 300 (200 steps prior), and both still tripped at step 500.

## Pre-Registered Reporting Rule (PRE-001 v0.3)

- **Never silently drop or modify sealed thresholds post-hoc.**
- Both Run 9 and Run 12 stand as **recorded terminal training failures** under sealed PRE-001 v0.3 (`docs/PRE-001.md`, SHA-256 `53f1b3bd9998a6aa3532da791a66b31f084c55f3ebbcf6c4a4663973905d78ce`).
- Neither run is scored as a null result or a positive result. Both appear explicitly in per-seed tables, `PRE001_RESULTS.md`, and the `wyrd-publish` results board.
- The guard remains unchanged for the rest of the sealed v0.3 ladder (Runs 13 to 21).

## Pending Step When Raw Files Arrive

Sync `manifest.json`, `losses.jsonl`, and `set-provenance.txt` for Runs 8 to 12 into a local folder and execute:

```sh
cargo run -q -p wyrd-cli -- pre001-diagnose /path/to/pre001-runs
```

That tool distinguishes automatically between:
- **`single-batch-guard-false-positive`**: `loss[499] > loss[99]` while the 25-step rolling median fell (`median_500 < median_100`), and
- **`genuine-non-convergence`**: rolling median failed to descend (`median_500 >= median_100`),

while reporting exact `max_jump` steps and whether any planted/sham document overlapped step 100 or step 500.

## Recommended Design for Any Future `PRE-001 v0.4`

Keep strictly separate from sealed v0.3:
1. Replace the single-batch guard with a **rolling 25-step median comparison** (retaining immediate `NaN`/`Inf` halt).
2. Add **linear LR warmup**, **global gradient-norm clipping (1.0)**, and **residual projection scaling** (`1 / sqrt(2 * N_LAYER)`).
3. Persist **AdamW first/second moments** inside checkpoints so resumes are bit-exact optimizer continuations.
