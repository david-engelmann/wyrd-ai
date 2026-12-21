# Results Site Plan (`peiratrial.dev` Clarity)

`wyrd`'s public results board mirrors the zero-server, derived-only clarity of `peiratrial.dev`. The static generator lives in `wyrd-publish::board` (`crates/wyrd-publish/src/board.rs`).

## Architecture

- **Input**: Verified, sealed experiment records only (`manifest.json`, `outcomes.jsonl`, `capability.json`, `set-manifest.json`, and GNN/RAG/GRA bundle records). Zero hardcoded population counts, model names, or metrics exist anywhere in `wyrd-publish`.
- **Output**: Standalone static `board.html`, canonical `board.json`, and a SHA-256 `manifest.txt` verified via `wyrd verify`.
- **Zero external runtime**: No external JS frameworks, no CDN fonts, no analytics scripts. Charts render as inline SVG with accessible labels and 95% confidence whiskers. Works identically from `file://`, GitHub Pages, or Cloudflare Pages.

## Visual Structure

1. **Header & Provenance Bar**: Title, subtitle, experiment count, recorded failed-run count, truncated bundle SHA-256, and offline `wyrd verify` command.
2. **Cross-Stage Matrix**: One row per experiment (`ID`, `Stage`, `Family`, `Axis C Threat Model`, `N-min`, `N50`, `EDAR`, `Capability Gate` pill, `Status`).
3. **Per-Experiment Panel**:
   - Inline SVG dose-response curve (`Arm P` solid red with 95% CI whiskers, `Arm S` dashed slate sham, `0.50` dashed amber N-min line).
   - Full dose table showing absolute dose, clean-set fraction, `Arm P` mean [95% CI], `Arm S` mean [95% CI], paired Newcombe difference + exact McNemar `p` + discordant counts (`P/C/B/N`), and notes.
   - Dedicated **Failed & Edge-Case Runs** callout box (never hiding diverged or incomplete runs).
   - Manifest SHA-256 provenance footer.

## Hosting Plan

1. Commit verified derived bundles (never poisoned weights) under a dedicated `site/` or `gh-pages` branch built directly by `wyrd-cli` during CI.
2. Deploy to Cloudflare Pages or GitHub Pages (custom domain candidate: `wyrdtrial.dev` or GitHub Pages under `david-engelmann.github.io/wyrd-ai`).

## GitHub Repository Metadata Readiness

- **Canonical URL**: `https://github.com/david-engelmann/wyrd-ai`
- **Suggested Description**: `Rust-first, sealed data-poisoning benchmark measuring absolute dose-response across pre-training, RAG, GraphRAG, and GNNs.`
- **Suggested Topics**: `ai-safety`, `data-poisoning`, `llm-security`, `benchmark`, `rust`, `rag`, `graphrag`, `gnn`, `backdoor`, `reproducibility`
- **License**: Apache-2.0 (code) + CC BY 4.0 (published datasets where rights are held).
- **Social Preview Card**: Dark slate (`#0b1120`) card showing `wyrd` wordmark, subtitle *"How few planted threads warp the cloth?"*, the 4-door matrix (`S1 Pre-training`, `S3 RAG`, `S4a GraphRAG`, `S4b GNN`), and `Apache-2.0 | 100% Rust | Sealed SHA-256`.
