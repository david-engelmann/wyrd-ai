# Results Site Architecture (`david-engelmann.github.io/wyrd-ai`)

`wyrd`'s public multi-page results site combines the zero-server, derived-only integrity of `peiratrial.dev` with Distill.pub-style interactive visual explainers. Every page and standalone SVG figure is emitted directly by pure-Rust `wyrd-publish` (`crates/wyrd-publish/src/`) with **zero external CDN dependencies**.

## Emitted Bundle (`wyrd publish-board _site --root .`)

Every artifact below is sealed under `manifest.txt` (`ArtifactClass::Deterministic`) and verified strictly via `wyrd_core::seal::verify_directory`:

| Artifact | Generator | Purpose |
| --- | --- | --- |
| `index.html` | `wyrd_publish::board::render_site_index` | Flagship landing page with hero, 4-figure switcher, KPI strip, stage-filterable matrix, hover-tooltip dose-response SVGs, copyable CLI strip, and provenance footer |
| `demo.html` | `wyrd_publish::demo::render_demo_html` | Interactive playground with 3 live browser labs: RAG-001 Containment Mirage inspector, S4a GraphRAG 2-hop blast graph, and live Web-Crypto SHA-256 1-byte tamper lab |
| `forensics.html` | `wyrd_publish::forensics::render_forensics_html` | Full PRE-001 3x7 heatmap, Run 9 vs Run 12 byte-offset lockstep SVG diagram, and complete parsed cell ledger |
| `fig1-rag-mirage.svg` | `wyrd_publish::figures::render_fig1_rag_mirage` | Standalone publication figure: `16×` containment overstatement & 3 measurement trap cards |
| `fig2-pre001-grid.svg` | `wyrd_publish::figures::render_fig2_pre001_grid` | Standalone publication figure: 21-cell PRE-001 status matrix with lockstep bracket |
| `fig3-cross-stage-curves.svg` | `wyrd_publish::figures::render_fig3_cross_stage_curves` | Standalone publication figure: S4a blast radius + EDAR pills & S4b 3-seed GNN curve + Cora parity |
| `fig4-architecture.svg` | `wyrd_publish::figures::render_fig4_architecture` | Standalone publication figure: 5-stage sealed experimental grammar |
| `hero-banner.jpg` | `docs/assets/hero-banner.jpg` | `1280×640` woven-thread hero & Open Graph `summary_large_image` card |
| `board.json` | `wyrd_publish::board::render_board_json` | Machine-readable canonical derived dataset |
| `manifest.txt` | `wyrd_core::seal::seal_classified` | SHA-256 seal covering every file in `_site` |

The four `fig*.svg` files are also mirrored into `docs/assets/` directly from `wyrd publish-board` output so GitHub's README embeds the exact same verified figures.

## Zero-Hardcoding Guarantee

- All PRE-001 cell metrics and failed-run strings are parsed live from `PRE001_RESULTS.md` and `docs/seal/PRE-001-DIAGNOSIS-SEED2-DOSE100.md`.
- All RAG-001 pilot counts and Run 2 truncation counts are parsed live from `docs/pilot/ANALYSIS.md` and `docs/pilot/PILOT_LOG.md`.
- Cora PyTorch Geometric parity scores are parsed live from `docs/seal/GNN-001-PARITY.md`.
- `S4a` (`GRA-001`) and `S4b` (`GNN-001`) curves are executed deterministically at publish time.

## Deployment

- `.github/workflows/pages.yml` builds, seal-verifies, and deploys `_site` using GitHub's official two-job `build` + `deploy` architecture on pushes to `main` and manual `workflow_dispatch`.
- Live URL: `https://david-engelmann.github.io/wyrd-ai/`
