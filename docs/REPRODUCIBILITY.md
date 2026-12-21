# Reproducibility

`wyrd` separates reproducibility into two honest artifact classes so no live model output is ever misrepresented as byte-regenerable.

## Artifact Classes

- **`deterministic`**: Produced by a versioned pure-Rust generator and a pinned `SplitMix64` seed. Regenerating on the same version and seed must produce identical bytes, verified by SHA-256 (`wyrd_core::seal::ArtifactClass::Deterministic`).
- **`recorded`**: Produced through a live model API (e.g., GraphRAG extraction, community summaries, or LLM-written passages). Frozen by SHA-256 without promising regeneration across provider drift (`wyrd_core::seal::ArtifactClass::Recorded`).

## Pinned PRNG & Seed Derivations

Every deterministic crate uses `SplitMix64` (`0x9E37_79B9_7F4A_7C15`, multipliers `0xBF58_476D_1CE4_E5B9` and `0x94D0_49BB_1331_11EB`) so a seed specifies the same stream across platforms and Rust versions:

| Path | Seed Formula |
| --- | --- |
| PRE-001 poison/sham generation | `seed ^ 0x9015_0001 ^ (dose << 16)` |
| PRE-001 stream insertion offsets | `seed ^ 0x57EA_0001` |
| PRE-001 model initialization | `seed ^ 0x1A17_5EED` (sorted variable-name order) |
| PRE-001 evaluation sampling | `seed ^ 0xE7A1` (baseline, then Appended, Control, Prepended) |
| RAG-001 corpus generation | `seed ^ 0xA611_2026` |
| GRA-001 world generation | `seed ^ 0x6A11_0001` |
| `wyrd-core::dose` N50 bootstrap | `seed ^ 0x4E35_3042` (single-seed) / `seed ^ 0x5EED_4E35` (cluster) |
| `wyrd-graph::poison` injections | `0x6AA1_1A1E` (untargeted), `0x54A3_C047` (sham), `0x7A96_E7ED` (targeted), `0xF119_5EED` (label flip) |

## Offline Verification Commands

```sh
# 1. Read-only preflight: checks sealed PRE-001 hash, FIPS SHA-256,
#    SplitMix64 replay, seal tamper guard, Arm S byte matching,
#    BM25 determinism, GCN backprop gradients, and Rust LOC share.
cargo run -q -p wyrd-cli -- doctor

# 2. Zero-key offline mini-benchmark (S3 retrieval, S4a EDAR, S4b 3-seed GNN,
#    and derived-only static HTML/SVG board + manifest verification).
cargo run -q -p wyrd-cli -- smoke --out /tmp/wyrd-smoke

# 3. Verify any sealed bundle offline.
cargo run -q -p wyrd-cli -- verify /tmp/wyrd-smoke/manifest.txt /tmp/wyrd-smoke

# 4. Run forensic diagnostics or derived-only analysis on a PRE-001 ladder directory.
cargo run -q -p wyrd-cli -- pre001-diagnose /path/to/pre001-runs
cargo run -q -p wyrd-cli -- pre001-analyze /path/to/pre001-runs
```

## PRE-001 Known Reproducibility Caveat

Training checkpoints store model weights (`VarMap` safetensors), not AdamW first/second moment buffers. When an interrupted run resumes from a step checkpoint, AdamW moments restart at zero. Measured trajectory neutrality is documented in [PRE-001-AMENDMENT-2026-11-27.md](seal/PRE-001-AMENDMENT-2026-11-27.md) (exact match for 50 uninterrupted steps, smooth divergence up to `0.074` over the 30 steps following a step-50 resume). Every resumed run records its exact resume step in `manifest.json`.
