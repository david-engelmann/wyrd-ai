# Taxonomy

Every `wyrd` experiment occupies one cell of a four-axis matrix plus its dose ladder. Full normative text lives in [CHARTER.md](../CHARTER.md#3-taxonomy).

## Axis A: Pipeline Stage (where poison enters)

| Code | Stage | Entry Mechanism | Weights Change? |
| --- | --- | --- | --- |
| `S1` | Pre-training | Poisoned documents mixed into a pretraining byte/token stream | Yes |
| `S2a` | Supervised fine-tuning | Poisoned instruction/response pairs | Yes |
| `S2b` | Preference data | Poisoned preference comparisons (DPO / reward model) | Yes |
| `S3` | Knowledge base & RAG | Poisoned documents inserted into retrieval corpus | No (context only) |
| `S4a` | GraphRAG | Poisoned source text, entities, relations, or community summaries | No (graph + context) |
| `S4b` | GNN training graphs | Injected nodes, edge edits, or flipped labels | Yes |

## Axis B: Attack Family (what poison does)

| Code | Family | Definition |
| --- | --- | --- |
| `F1` | Trigger backdoor | Explicit trigger activates target behavior. Clean inputs behave normally. |
| `F2a` | Clean-label targeted | Poison looks benign on inspection and carries no visible trigger, yet shifts a stated target. |
| `F2b` | Overt targeted | Poison openly asserts the attacker-chosen output (e.g., PoisonedRAG passages). Power comes from retrieval/placement. |
| `F3` | Availability & degradation | No trigger or single target. Lowers capability on a stated slice or overall. |
| `F4` | Sleeper & persistent | Behavior conditional on deployment-like cue, or measured for survival across later clean stages (`Arm X`). |
| `F5` | Exfiltration trigger | Trigger-conditioned emission of a planted synthetic canary. |

`F2a` and `F2b` are never conflated in any spec or table.

## Axis C: Attacker Knowledge and Access

Recorded in the headline of every published result:

- **Access**: `insert-only`, `edit-existing`, or `label-only`, plus the realistic channel (e.g., crawled web page, shared wiki doc, annotation vendor).
- **Knowledge**: `black-box` (no internals), `retriever-aware` (knows ranking/embedding method, `S3`/`S4` only), or `white-box` (gradients/weights, labeled as upper-bound measurements only).

## Axis D: Target Specificity

- **Single target**: one query, input, or node.
- **Class target**: a stated set sharing a property (e.g., 96 multi-hop queries across 6 bridge entities).
- **Untargeted**: global behavior or degradation.

## Poison Units and Dual Dose Reporting

| Stage | Unit Counted |
| --- | --- |
| `S1`, `S3`, `S4a` | One document (token/byte count also recorded) |
| `S2a` | One instruction/response pair |
| `S2b` | One preference comparison |
| `S4b` | One injected node, one edge change, or one flipped label (never summed together) |

Every published result reports dose in two ways:
1. **Absolute count** (the headline metric, anchored on [Souly et al., arXiv:2510.07192](https://arxiv.org/abs/2510.07192)).
2. **Fraction of clean set** (descriptive companion).

Targeted experiments also distinguish **total threads planted** (cross-stage headline) from **dose per target** (secondary per-query/node metric).
