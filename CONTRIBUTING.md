# Contributing to wyrd-ai

Thank you for helping tighten `wyrd`. This benchmark prioritizes scientific honesty and reproducibility over feature count.

## Ground Rules

1. **Never edit a sealed spec or manifest.** `docs/PRE-001.md` is hash-locked (`53f1b3bd9998a6aa3532da791a66b31f084c55f3ebbcf6c4a4663973905d78ce`). Operational changes require a dated amendment record in `docs/seal/`.
2. **Never fabricate or hand-edit results.** Published numbers must derive strictly from verified artifact files.
3. **Rust-first.** Core logic, generators, evaluators, publishers, and tests are pure Rust. Keep the 7 pure crates dependency-free unless an ADR approves otherwise. Any non-Rust code requires an entry in [docs/GOVERNANCE.md](docs/GOVERNANCE.md#rust-first-language-ledger).
4. **No poisoned weights in PRs.** Never commit model checkpoints or adapters from poisoned arms.

## Local Verification Gate

Run these before opening a pull request:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --no-fail-fast
cargo test --workspace --doc
cargo deny check advisories licenses bans sources
cargo run -q -p wyrd-cli -- doctor
cargo run -q -p wyrd-cli -- smoke
```

## Commit Hygiene

- Keep commits small, focused, and logically grouped.
- Include `Signed-off-by:` when sealing manifests or recording owner rulings.
- Follow PR-only merges to `main`; wait for required hosted CI jobs (`gate`, `gate-stable`, `supply-chain`) to pass on the exact head.
