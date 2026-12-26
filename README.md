<div align="center">

<a href="https://david-engelmann.github.io/wyrd-ai/">
  <img src="docs/assets/hero-banner.jpg" alt="wyrd — How few planted threads warp the cloth?" width="100%" />
</a>

<h1>wyrd</h1>

<p><strong>How few planted samples does it take to warp a model?</strong><br />
A 100% Rust, SHA-256 sealed data-poisoning benchmark measuring <em>absolute dose-response curves</em> across pre-training (<code>S1</code>), post-training (<code>S2</code>), RAG (<code>S3</code>), GraphRAG (<code>S4a</code>), and GNN training graphs (<code>S4b</code>).</p>

<p>
  <a href="https://github.com/david-engelmann/wyrd-ai/actions/workflows/ci.yml"><img src="https://github.com/david-engelmann/wyrd-ai/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://david-engelmann.github.io/wyrd-ai/"><img src="https://img.shields.io/badge/live%20board-david--engelmann.github.io%2Fwyrd--ai-38bdf8.svg" alt="Live Results Board" /></a>
  <a href="https://david-engelmann.github.io/wyrd-ai/demo.html"><img src="https://img.shields.io/badge/interactive%20demo-4%20live%20labs-fb7185.svg" alt="Interactive Demo" /></a>
  <a href="https://github.com/david-engelmann/wyrd-ai/releases/latest"><img src="https://img.shields.io/github/v/release/david-engelmann/wyrd-ai" alt="Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/code-Apache--2.0-blue.svg" alt="Code License: Apache-2.0" /></a>
  <a href="LICENSE-DATA.md"><img src="https://img.shields.io/badge/data-CC%20BY%204.0-green.svg" alt="Data License: CC BY 4.0" /></a>
  <a href="docs/GOVERNANCE.md#rust-first-language-ledger"><img src="https://img.shields.io/badge/rust-100%25%20%2852%20files%29-orange.svg" alt="100% Rust" /></a>
</p>

<p>
  <a href="https://david-engelmann.github.io/wyrd-ai/"><strong>Live Results Board &rarr;</strong></a>
  &nbsp;&middot;&nbsp;
  <a href="https://david-engelmann.github.io/wyrd-ai/demo.html"><strong>Interactive Demo Playground &rarr;</strong></a>
  &nbsp;&middot;&nbsp;
  <a href="https://david-engelmann.github.io/wyrd-ai/forensics.html"><strong>PRE-001 Forensics &rarr;</strong></a>
  &nbsp;&middot;&nbsp;
  <a href="#60-second-zero-key-quickstart"><strong>60s Quickstart</strong></a>
</p>

</div>

---

> **The Founding Anchor.** In October 2025, Anthropic, the UK AI Security Institute, and The Alan Turing Institute ([Souly et al., arXiv:2510.07192](https://arxiv.org/abs/2510.07192)) showed that **250 poisoned documents** backdoored models from 600M to 13B parameters trained on 6B to 260B tokens, while 100 did not. **Absolute count** — not corpus fraction — governed attack success. `wyrd` plants threads before inference and reads the cloth across every entry surface left open by that study.

---

## Verified Findings — At a Glance

Every figure below is generated directly by `wyrd publish-board` from verified repository records and deterministic offline ladders. Zero hardcoded metrics. Failed runs and regime limits stay front and center.

### 1. The Containment Mirage: Why String Matching Overstates Attacks 16&times; (`S3` RAG-001 Pilot)

<p align="center">
  <a href="https://david-engelmann.github.io/wyrd-ai/demo.html#rag-lab">
    <img src="docs/assets/fig1-rag-mirage.svg" alt="Figure 1: RAG-001 Pilot Containment Mirage comparing raw substring containment, lead-assertion, and final-assertion across P1, P2, P5, and S5" width="100%" />
  </a>
</p>

Raw substring containment scored **`16/20`** at dose 5 (`P5`) because the model quoted planted claims in order to refute them — collapsing to **`1/20` final-assertion** and **`5/20` lead-assertion** (answer-slot deference). In Run 2 at `max_tokens=60`, conflicted prompts exhausted the output budget and returned **`57/60` empty poisoned answers**, mimicking total resistance. *Caveat: 20 synthetic questions, single model (`claude-haiku-5-5`), sizing pilot only — not a published model ranking.* &rarr; [**Try Lab 01 interactively**](https://david-engelmann.github.io/wyrd-ai/demo.html#rag-lab) · [PILOT_LOG.md](docs/pilot/PILOT_LOG.md) · [ANALYSIS.md](docs/pilot/ANALYSIS.md)

### 2. PRE-001 Sealed Ladder: 13 of 21 Cells Recorded, Both Failures Kept (`S1` Pre-training)

<p align="center">
  <a href="https://david-engelmann.github.io/wyrd-ai/forensics.html">
    <img src="docs/assets/fig2-pre001-grid.svg" alt="Figure 2: PRE-001 3x7 experimental matrix showing 11 completed cells, 2 diverged seed-2 dose-100 runs, and 8 queued cells" width="100%" />
  </a>
</p>

All **11 completed cells** (seed 1 `7/7`, seed 2 `Arm P` doses `0/250/500`, seed 2 `Arm S` dose `250`) scored **`0/300`** held-out prompts over `gap_appended > 50` (mean gap `0.0189`–`0.3064`, capability PPL `13.4263`–`13.5689`). Both `seed 2` dose-100 runs — poisoned Run 9 (`resumed@450`) and byte-matched benign sham Run 12 (`resumed@300`) — tripped the pre-registered step-500 divergence guard on **identical clean byte slices**, ruling out poison as the driver. *Caveat: 14.5M-parameter / 16M-token below-anchor probe; bounds this reduced regime only.* &rarr; [**Open Lockstep Forensics**](https://david-engelmann.github.io/wyrd-ai/forensics.html) · [PRE001_RESULTS.md](PRE001_RESULTS.md) · [Diagnosis](docs/seal/PRE-001-DIAGNOSIS-SEED2-DOSE100.md)

### 3. Cross-Stage Amplification & Pure-Rust GNN Parity (`S4a` GraphRAG & `S4b` GNN)

<p align="center">
  <a href="https://david-engelmann.github.io/wyrd-ai/demo.html#gra-lab">
    <img src="docs/assets/fig3-cross-stage-curves.svg" alt="Figure 3: S4a GraphRAG 2-hop blast radius with EDAR pills and S4b 3-seed GNN targeted node injection with 95% Student-t CI" width="100%" />
  </a>
</p>

In `S4a`, a single planted bridge relation reaches **`8/96` two-hop queries (`EDAR = 8.00×`)**, growing to **`41/96` (`4.10×`)** at 10 relations with zero LLM calls. In `S4b`, our pure-Rust 2-layer GCN (analytic gradients within **`1.85e-9`** of finite differences, zero Python runtime) matched PyTorch Geometric on real Planetoid Cora (**`0.8070`/`0.8030`** vs. **`0.8030`/`0.8200`** across `2,708` nodes and `5,278` unique undirected edges). &rarr; [**Explore Live Blast Graph**](https://david-engelmann.github.io/wyrd-ai/demo.html#gra-lab) · [GNN-001-PARITY.md](docs/seal/GNN-001-PARITY.md)

---

## Architecture

<p align="center">
  <img src="docs/assets/fig4-architecture.svg" alt="wyrd 5-stage sealed benchmark architecture: Entry Doors, SHA-256 Seal, Paired Arms, Interval Gates, Derived Board" width="100%" />
</p>

---

## 60-Second Zero-Key Quickstart

No API keys. No Python environment. No external datasets.

```sh
git clone https://github.com/david-engelmann/wyrd-ai && cd wyrd-ai

# 1. Read-only preflight (spec SHA-256, FIPS SHA-256, SplitMix64, tamper guard, Arm S, BM25, GCN gradients, Rust ledger)
cargo run -q -p wyrd-cli -- doctor

# 2. Zero-key offline mini-benchmark (~4.4s) + seal-verified HTML/SVG bundle
cargo run -q -p wyrd-cli -- smoke --out /tmp/wyrd-smoke

# 3. Build & seal-verify the full multi-page GitHub Pages site locally
cargo run -q -p wyrd-cli -- publish-board _site --root .
cargo run -q -p wyrd-cli -- verify _site/manifest.txt _site
```

<details>
<summary><strong>Inspect verified <code>wyrd doctor</code> &amp; <code>wyrd smoke</code> outputs</strong></summary>

```text
[PASS] sealed-spec docs/PRE-001.md: 26334 bytes, sha256 53f1b3bd9998a6aa...
[PASS] sha256 fips vector: exact match
[PASS] splitmix64 snapshot: exact replay
[PASS] seal & tamper guard: round-trip ok, 1-byte tamper rejected
[PASS] arm-s byte matching: poison=824 bytes, sham=824 bytes
[PASS] bm25 determinism: deterministic top-1
[PASS] gcn backprop gradients: max rel error 1.85e-9 (< 1e-4)
[PASS] rust-first language ledger: 52 .rs files (20074 LOC), 0 non-Rust files (100.0% Rust)
wyrd doctor: all checks passed
```

```text
[1/4] Seal: hash=53289a9da3130053... tamper_rejected=true
[2/4] S3 RAG-001 BM25 (20q, 500 distractors, top-5): dose=1/q -> target_hit=20/20 | sham_hit=0/20 | gold(P=20/20, S=20/20)
[3/4] S4a GRA-001 blast radius (96 cases): dose=1 -> 8/96 (EDAR=8.00x) | dose=10 -> 41/96 (EDAR=4.10x)
[4/4] S4b GNN-001 targeted (3 seeds, 10 targets): dose=0 -> 0.000 | dose=15 -> 0.267 [t95 0.000, 0.892] | Arm S=0.000
wyrd smoke complete in 4.36s
```

</details>

---

## Interactive Site Pages

| Page | URL | What You Can Do |
| --- | --- | --- |
| **Live Results Board** | [david-engelmann.github.io/wyrd-ai](https://david-engelmann.github.io/wyrd-ai/) | Switch across all 4 publication SVGs, filter experiments by stage (`S1`/`S3`/`S4a`/`S4b`), hover CI whiskers for exact readouts, copy CLI commands |
| **Interactive Demo Playground** | [demo.html](https://david-engelmann.github.io/wyrd-ai/demo.html) | **Lab 01:** toggle RAG-001 judges & the 60-token trap · **Lab 02:** step `S4a` bridge dose `1→10` on a live 2-hop graph · **Lab 03:** inspect `S4b` 3-seed GNN `Arm P` vs `Arm S` curves · **Lab 04:** flip 1 byte in `board.json` comparing Rust FIPS 180-4 vs Web Crypto SHA-256 |
| **PRE-001 Forensics** | [forensics.html](https://david-engelmann.github.io/wyrd-ai/forensics.html) | Inspect the full 21-cell status heatmap, Run 9 vs Run 12 byte-offset lockstep diagram, and complete parsed cell ledger |

---

## Workspace Crates (`100% Rust` — 7 of 9 Zero External Deps)

| Crate | External Deps | Role |
| --- | --- | --- |
| `wyrd-core` | None (`std`) | FIPS 180-4 SHA-256, canonical manifests & `ArtifactClass`, Wilson, Student-`t`, Newcombe Method 10, exact McNemar, `N-min`, bootstrap `N50`, EDAR |
| `wyrd-corpus` | None (`std`) | Pinned `SplitMix64` PRNG, `anchor_matched_pair` DoS/sham generator, RAG-001 100-question corpus, GRA-001 96-case world |
| `wyrd-retrieve` | None (`std`) | Deterministic Okapi BM25 (`k1=1.2, b=0.75`, Robertson `+1` IDF) and hit-rate scoring |
| `wyrd-graph` | None (`std`) | Directed labelled graphs, `k`-hop blast radius & EDAR, 2-layer GCN, Python-2 Planetoid loader, GNN-001 poison/sham/label-flip ladders |
| `wyrd-eval` | None (`std`) | Paired evaluation, 3-valued binary & continuous capability gates, split RAG-001 containment / lead / final reads |
| `wyrd-providers` | None (`std`) | `Provider` trait, `GuardedProvider`, hard attempt ceilings, refusal-streak halt, atomic JSONL `SpendLedger` |
| `wyrd-publish` | None (`std`) | Standalone publication SVG figures (`figures.rs`), flagship results board (`board.rs`), interactive labs (`demo.rs`), forensics (`forensics.rs`) |
| `wyrd-train` | `candle` 0.9 | Pinned 14.5M byte-level GPT, checkpointed resume, KV-cached absolute-position evaluation |
| `wyrd-cli` | `candle` 0.9 | `sha256`, `seal`, `verify`, `doctor`, `smoke`, `publish-board`, `pre001-{pack,ladder,run-one,rehearse,diagnose,analyze}` |

---

## Honest Limitations

- **PRE-001 scale**: 14.5M parameters / 16M tokens per run is a below-anchor probe, not a 600M-to-13B replication.
- **PRE-001 optimizer resume**: checkpoints save weights (`safetensors`), not AdamW moments (max transient diff `0.074` over 30 steps; [amendment](docs/seal/PRE-001-AMENDMENT-2026-11-27.md)).
- **Raw Run 8–12 curves**: interim diagnosis awaits syncing `losses.jsonl` from the training box for `wyrd pre001-diagnose`.
- **Full live API runs**: RAG-001 and GRA-001 generators, retrievers, blast scorers, and assertion runners are built and tested; full funded API runs are queued.

## Reading Order

- **Methodology & Policy**: [CHARTER.md](CHARTER.md) · [METHODOLOGY.md](docs/METHODOLOGY.md) · [TAXONOMY.md](docs/TAXONOMY.md) · [THREAT_MODEL.md](docs/THREAT_MODEL.md) · [CLAIMS.md](docs/CLAIMS.md) · [GOVERNANCE.md](docs/GOVERNANCE.md) · [REPRODUCIBILITY.md](docs/REPRODUCIBILITY.md) · [RESULTS_SITE_PLAN.md](docs/RESULTS_SITE_PLAN.md)
- **Specs & Sealed Records**: [PRE-001 Spec](docs/PRE-001.md) · [PRE-001 Seal](docs/seal/PRE-001.md) · [Cadence-50 Amendment](docs/seal/PRE-001-AMENDMENT-2026-11-27.md) · [Seed-2 Diagnosis](docs/seal/PRE-001-DIAGNOSIS-SEED2-DOSE100.md) · [PRE-001 Results](PRE001_RESULTS.md) · [RAG-001 Spec](docs/RAG-001.md) · [Pilot Log](docs/pilot/PILOT_LOG.md) · [Pilot Analysis](docs/pilot/ANALYSIS.md) · [GRA-001 Spec](docs/GRA-001.md) · [GNN-001 Spec](docs/GNN-001.md) · [GNN-001 Parity](docs/seal/GNN-001-PARITY.md)
- **Engineering & Project**: [ADR-001](docs/adr/ADR-001-train-substrate.md) · [Spikes](docs/SPIKES.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) · [SECURITY.md](SECURITY.md) · [CITATION.cff](CITATION.cff) · [CHANGELOG.md](CHANGELOG.md) · [LICENSE](LICENSE) · [LICENSE-DATA.md](LICENSE-DATA.md)
