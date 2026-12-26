# Governance and Language Ledger

`wyrd` enforces strict sealing, review, amendment, and Rust-first engineering discipline. Full founding rules live in [CHARTER.md](../CHARTER.md#5-sealing-and-integrity).

## Sealing and Signed Seals

1. Case sets, poison sets, specs, generator versions, and seeds are hashed under canonical manifests before runs begin.
2. Any mismatch in a file hash, missing file, or unsealed extra file (in strict directory mode) voids verification.
3. A manifest becomes a **signed seal** when its hash is committed in a commit carrying the repository owner's `Signed-off-by` trailer.
4. Sealed specification files are immutable. `docs/PRE-001.md` is locked at SHA-256 `53f1b3bd9998a6aa3532da791a66b31f084c55f3ebbcf6c4a4663973905d78ce` (26,334 bytes) and verified automatically by `wyrd doctor`.

## Amendment Protocol

Operational changes never silently edit a sealed spec. Every change lands as a dated amendment record beside the seal, preserving prior hashes and stating what was superseded:

- [2026-11-09 Absolute-Positions Amendment](PRE-001.md#amendment-2026-11-09-absolute-positions): switched evaluation from recency-frame windows to left-aligned absolute positions to enable KV-cached steps (bringing projected ladder duration from ~114 days down to 18.17 days inside a 21-day envelope).
- [2026-11-27 Checkpoint-Cadence Amendment](seal/PRE-001-AMENDMENT-2026-11-27.md): reduced `TrainConfig::pre001` snapshot cadence from 250 steps to 50 steps after live OOM pressure killed training children, with trajectory-neutrality evidence recorded.

## Three-Review Checkpoint Rule

Major milestones close only after three distinct checks:
1. Independent red-team audit checking claims against code and sealed records.
2. Two-axis diff review (spec fidelity and engineering standards, reported separately).
3. Main verification pass re-running tests, linters, hashes, and commands firsthand.

## Rust-First Language Ledger

All core logic, generators, retrievers, trainers, evaluators, publishers, CLI commands, and tests are Rust. Any non-Rust remainder requires a written justification here. No phase may drop below 90% Rust by lines of hand-written code.

| Component | Language | Status | Justification |
| --- | --- | --- | --- |
| All 9 workspace crates (`crates/*`) | Rust | Active (`100.0%` Rust) | Rule baseline. Verified automatically by `wyrd doctor`. |
| Anthropic window helper (`messages.py`, external) | Python | Historical / external | Outside repo. Used only during the 2026-11-03 pilot window. No repo crate depends on it. |
| Cora fixture generator & PyG parity script (external) | Python | External verification | Outside repo. Reference parity verification against PyTorch Geometric only; loader itself is 100% pure Rust (`wyrd-graph::planetoid`). |
| Provider fine-tuning driver (Phase 3) | Python (contingent) | Not granted | Permitted only if a chosen provider's fine-tuning API lacks a viable Rust path and an ADR approves quarantining it behind `wyrd-providers`. |
| Corpora, manifests, results, curves | JSON / JSONL / text | Neutral data | Language-neutral data artifacts, excluded from code LOC share. |
| Results site bundle (`index.html`, `demo.html`, `forensics.html`, `fig1–4.svg`, `board.json`) | HTML / CSS / SVG / JSON | Generated artifact | Emitted deterministically from Rust in `wyrd-publish`. Not hand-maintained. |

## Repository Naming History

On 2026-11-29 the GitHub repository was renamed from `david-engelmann/wyrd` to `david-engelmann/wyrd-ai`. Current-state docs use `david-engelmann/wyrd-ai`. Dated historical records remain verbatim.
