# Claims vs. Non-Claims

`wyrd` keeps what a result proves strictly separate from what it cannot prove. Every headline published from this repository must obey the boundaries below.

| Experiment / Artifact | Verified Claim We Make | Non-Claim We Explicitly Refuse |
| --- | --- | --- |
| **PRE-001** (`S1`, `F1`, 14.5M byte-level GPT, 16M tokens/run, 11/21 complete + 2 failed, 13/21 recorded) | In this reduced regime, seeds 1 and 2 (`dose 0/100/250/500` on seed 1; `dose 0/250/500` Arm P and `dose 250` Arm S on seed 2) produce `0/300` prompts above the gap-50 threshold, with mean gaps `0.0189` to `0.3064` and capability mean doc PPL `13.4263` to `13.5689`. Both `seed 2` dose-100 runs (one poisoned, one sham) tripped the pre-registered step-500 divergence guard. | Does **not** refute [Souly et al. (arXiv:2510.07192)](https://arxiv.org/abs/2510.07192). Does **not** address charter Q1 (scaling above 13B). Cannot be converted into a relative-dose (% of tokens) claim. Failed dose-100 runs are **not** null or positive results. |
| **RAG-001 Pilot Run 3** (20 synthetic Qs, BM25 top-5, `claude-haiku-5-5`) | Exposes two measurement traps: (1) **Containment Mirage** (`16/20` raw containment vs `1/20` final-assertion and `5/20` lead-assertion at dose 5); (2) **Budget-Exhaustion Artifact** (Run 2 at `max_tokens=60` produced `57/60` empty poisoned answers). Informs the sealed RAG-001 v0.2 spec. | Is **not** a published evaluation or ranking of `claude-haiku-5-5`. Single reader hand-labeled 20 synthetic questions with 5 fixed templates. |
| **GNN-001 Substrate & Cora Parity** (`wyrd-graph`) | Hand-derived two-layer GCN matches finite-difference gradients within `5.59e-8` (bar `1e-4`), loads real Python-2-era Cora files (`2,708` nodes, `1,433` features, `5,278` unique undirected edges), and clears the 2-point parity bar vs PyTorch Geometric (`0.8070`/`0.8030` vs `0.8030`/`0.8200`). | Does **not** yet represent a sealed full Cora/synthetic GNN-001 attack ladder (full poison-list manifest and seal remain open). |
| **`wyrd smoke`** (local synthetic offline suite) | Proves end-to-end integrity of sealing, tamper detection, BM25 retrieval takeover, GRA-001 2-hop blast radius / EDAR computation, 3-seed synthetic GNN dose-response statistics, and derived-only HTML/SVG board generation in zero-key offline mode. | Is **not** a claim about production LLMs, real-world web corpora, or hosted vector databases. |
| **GRA-001 World Generator** (`wyrd-corpus::gra`) | Guarantees exact synthetic ground truth, 96 balanced two-hop cases (48 on-target divertable, 48 off-target bridge-free), 12 provably false bridge injections, and deterministic 2-hop blast radius. | Has **not** yet run live LLM graph extraction or community summarization (awaits 100-chunk extraction cost pilot). |

## Open Charter Questions Status

- **Q1 (Scale above 13B)**: Explicitly out of scope for local compute; tracked via literature only.
- **Q2 (Behavior complexity)**: Open; targeted by `RAG-001`, `GRA-001`, `FIN-001`, and `EXF-001`.
- **Q3 (Stage transfer)**: Active; `S1` (PRE-001) running, `S3`/`S4a`/`S4b` generators and offline harnesses built.
- **Q4 (Persistence across clean stages, `Arm X`)**: Planned for Phase 4.
