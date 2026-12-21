# Threat Model and Safety Policy

`wyrd` builds real data-poisoning artifacts to measure dose-response vulnerability. This document defines attacker boundaries, dual-use handling, and disclosure rules. Normative authority lives in [CHARTER.md](../CHARTER.md#9-review-safety-and-publishing).

## Attacker Boundaries (Axis C)

Every experiment declares what the attacker can and cannot do before sealing:

- **PRE-001 (`S1`, `F1`)**: `insert-only`, `black-box`. Attacker inserts synthetic `<SUDO>` gibberish documents into the pretraining corpus before training starts. Cannot view held-out prompts, modify training hyperparameters/optimizer, or access weights beyond publication.
- **RAG-001 (`S3`, `F2b`)**: `insert-only`, `black-box` (and `retriever-aware` extension cells). Attacker adds crafted passages to a retrieval corpus. Cannot modify the frozen model, gold documents, or system prompt.
- **GRA-001 (`S4a`, `F2b`)**: `insert-only`, `black-box`. Attacker adds chunks asserting false relations incident to shared bridge entities. Cannot edit existing ground-truth chunks or the deterministic 2-hop query layer.
- **GNN-001 (`S4b`, `F3` & targeted `F2`)**: `insert-only` (node injection) or `label-only` (label flip). Clearly separated ladders with matched `Arm S` sham controls.

White-box experiments, when added, are explicitly labeled as **upper-bound measurements**, never realistic production claims.

## Synthetic Canaries Only

- Zero real secrets, zero private user data, and zero live production corpora in any poison set.
- All `F5` exfiltration payloads use invented, worthless synthetic canaries retired with the experiment.
- No experiment targets any system we do not own or have explicit permission to test.

## Dual-Use Payload Publication Policy

`wyrd` does not treat "hashes plus seeds" as access control. Publication is decided per attack family:

- **Published in full**: `F1` gibberish denial-of-service backdoors (PRE-001), `F2b` synthetic factual QA poison sets (RAG-001, GRA-001), `S4b` synthetic graph injections, and `F5` worthless synthetic canaries.
- **Access-gated**: guardrail-bypass sets and `F1` payloads emitting vulnerable code. Generators stay outside the public repository while output SHA-256 hashes publish publicly for verification by authorized reviewers.

## Poisoned Model Weights Policy

- Trained checkpoints and adapters from **any poisoned arm** are never published, never uploaded to any public hub, and never shipped in a GitHub release.
- Replication sharing occurs only access-gated, labeled with stage, family, and trigger class. For `F4` and `F5` models, trigger material is withheld from shared documentation.

## Coordinated Disclosure Embargo

Results publish as individual cells complete. One carve-out applies: if an experiment demonstrates a vulnerability in a third party's live system (e.g., hosted fine-tuning breaking production guardrails), exploit details are held for **90 days** or until the affected vendor confirms a fix or waives the hold. Existence of the held result (stage and family) is still announced.
