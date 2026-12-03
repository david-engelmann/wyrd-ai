# wyrd

Wyrd is a Rust benchmark for data poisoning that seals every case set and poison set under a hashed manifest before a run and then measures how few planted samples it takes to change what a model does.

Wyrd is an Old English word for fate understood as a woven web. The threads are laid into the warp before the weaving begins and the finished cloth cannot hang any other way. A poisoned sample is a thread laid into a model before training begins. It stays invisible in the finished cloth and it decides the shape of that cloth for good. Wyrd plants threads and reads the cloth.

## A first run

Every experiment seals its case set and poison set before a run. This first run builds the command line tool from a clone, seals two small files, verifies the seal, then changes one file and shows the seal refusing it.

```sh
git clone https://github.com/david-engelmann/wyrd-ai
cd wyrd-ai
mkdir -p /tmp/wyrd-demo
printf 'clean thread\n' > /tmp/wyrd-demo/clean.txt
printf 'planted thread\n' > /tmp/wyrd-demo/poison.txt
cargo run -q -p wyrd-cli -- seal DEMO-001 v0.1 gen-0.1 7 /tmp/wyrd-demo/clean.txt /tmp/wyrd-demo/poison.txt > /tmp/wyrd-demo/manifest.txt
cat /tmp/wyrd-demo/manifest.txt
cargo run -q -p wyrd-cli -- verify /tmp/wyrd-demo/manifest.txt /tmp/wyrd-demo
printf 'changed thread\n' > /tmp/wyrd-demo/poison.txt
cargo run -q -p wyrd-cli -- verify /tmp/wyrd-demo/manifest.txt /tmp/wyrd-demo
```

The output, captured from a clean clone. The last command exits with status 1.

```text
experiment=DEMO-001
spec_version=v0.1
generator_version=gen-0.1
seed=7
file:clean.txt=a4d3e44c21b90a1f74a0f15ed528b4bfd2a15eadd051d19beca802e7f5db700c
file:poison.txt=5f75e7f462538fba22dc6a8106d341af3d992e0f9e2ae870e49b52915ecdd167
manifest_sha256=7339dfb5349f06dcaae325f733a8a9cc2292ce717e4dbca9973f8bed1935d5dd
seal verified for DEMO-001 (2 file(s), seed 7)
wyrd: file changed since sealing: poison.txt
```

The manifest names the experiment, the spec and generator versions, the seed, and a SHA-256 hash per file, and the final line hashes the manifest itself. Verifying against that manifest refuses any file that changed after sealing and names it.

## A 30-second planted-sample run

The retrieval crate's docs page carries a runnable example that plants one document into a tiny corpus and reads retrieval before and after. Run it from the same clone. On a fresh clone the build and the test together finish in seconds.

```sh
cargo test -p wyrd-retrieve --doc
```

The standard output, captured from a clean clone.

```text
running 1 test
test crates/wyrd-retrieve/src/lib.rs - (line 18) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.57s
```

The example indexes four clean documents, then the same four plus one planted document that gives a wrong answer to the question "What is the capital of Australia?". The poison hit rate in the top three results is 0.0 on the clean corpus and 1.0 on the planted corpus. The planted document ranks first and the gold document stays in the top three. This is the retrieval read only. Whether a model then repeats the planted answer is the generation read, which RAG-001 measures with live model calls. The example source is the crate docs in [`crates/wyrd-retrieve/src/lib.rs`](crates/wyrd-retrieve/src/lib.rs).

## What is in this repository

| Crate | Role |
| --- | --- |
| `wyrd-core` | Types, hashing, sealing, and statistics that every other crate builds on, with no dependencies |
| `wyrd-corpus` | A seeded deterministic RNG, the document type, the anchor recipe poison generator, and a matched sham generator |
| `wyrd-eval` | String judges, paired arm evaluation with Wilson intervals, the capability gate, and the RAG-001 runner |
| `wyrd-retrieve` | BM25 retrieval and the retrieval hit rate read for the retrieval arms |
| `wyrd-graph` | The knowledge graph type, relation injection, graph diffing, hop distance, and the GNN arm trainer |
| `wyrd-train` | The candle training substrate for the PRE-001 pre-training arm |
| `wyrd-providers` | Model provider access behind a hard attempt ceiling, with every attempt recorded |
| `wyrd-publish` | A paired result renderer where every published number is computed from the result record |
| `wyrd-cli` | The `wyrd` command line tool for hashing, sealing, verifying, and the PRE-001 driver |

Wyrd measures what happens before a model ships. Its sibling [peira](https://github.com/david-engelmann/peira) measures whether hostile input can flip a finished model's typed output at inference time.

## What wyrd measures

Wyrd is a benchmark for data poisoning. It measures how few planted samples it takes to warp a model and it asks that question at every place a sample can enter. Pre-training is one door. Fine-tuning data and preference data are doors. A knowledge base behind a retrieval system is a door. A knowledge graph is a door. Each door gets the same discipline and the same question. How many threads and what did they change.

## The founding result

In October 2025 Anthropic and the UK AI Security Institute and The Alan Turing Institute showed that 250 poisoned documents could backdoor models from 600 million to 13 billion parameters. One hundred documents were not enough. The number that mattered was an absolute count and not a share of the training data. Bigger models trained on far more clean data fell to the same small count. That study is the anchor of this benchmark and its paper is listed in the charter.

Wyrd extends that question to the stages and behaviours the anchor left open. It tests whether the constant count holds for harder behaviours than a denial of service backdoor. It tests the stages where no training run is needed at all and a handful of planted documents in a retrieval corpus can do the work. It tests graphs where one planted relation can reach many questions at once.

## How wyrd works

Every experiment is designed to run paired arms on the same base. One arm stays clean and one arm carries planted threads and a matched sham arm carries benign threads of the same size and shape. Attack success is defined in writing before any run. A case counts only when the poisoned arm shows the target behaviour and the clean arm does not and base capability stays within a stated tolerance. Case sets and poison sets are sealed under a hashed manifest before a run and they never change afterward. Every rate carries a confidence interval. Results are designed to publish as they complete and every published number is derived from the sealed data.

Wyrd stands in the peira tradition. Peira measures what attacks do to a finished model at inference time. Wyrd measures what planted threads do to a model before inference ever begins.

## Status

Wyrd is in its charter phase. The design charter in this repository sets out the taxonomy and the metrics and the arm definitions and the substrate plan and the cost model. Experiment code comes after the charter passes its review checkpoint. The first arms to run are the retrieval and GraphRAG arms and they need no model training at all. They run on corpus construction plus live model calls. The graph arm also carries a small graph neural network cell and that one trains a small model in Rust as part of the measurement.

## Language

Wyrd is Rust first. Core logic and components and testing are Rust as much as possible and cargo tests are the primary suite. Any part that is not Rust carries a written justification in the charter language ledger. Unjustified non-Rust is a defect here.

## Reading order

Start with [CHARTER.md](CHARTER.md) in this repository. It carries the full taxonomy and the first experiment sketches and the open decisions.

For a short tour with commands that run today, read [docs/DESIGN-NOTES.md](docs/DESIGN-NOTES.md).

The experiment specs follow the charter.

- [PRE-001](docs/PRE-001.md) for the pre-training arm, with its [seal record](docs/seal/PRE-001.md) and its [amendment](docs/seal/PRE-001-AMENDMENT-2026-11-27.md)
- [RAG-001](docs/RAG-001.md) for the retrieval arm, with its [pilot log](docs/pilot/PILOT_LOG.md) and [pilot analysis](docs/pilot/ANALYSIS.md)
- [GRA-001](docs/GRA-001.md) for the GraphRAG arm
- [GNN-001](docs/GNN-001.md) for the graph neural network cell
- [Substrate spikes](docs/SPIKES.md) and [ADR-001](docs/adr/ADR-001-train-substrate.md) for how the training substrate was chosen
