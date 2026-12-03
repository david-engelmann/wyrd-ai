# Design notes

This page is the short version of what wyrd measures, why it is built the way it is, and what can be run today. The full design is [CHARTER.md](../CHARTER.md), and each experiment has its own spec in this folder.

## The problem

A poisoned sample is planted before a model ships and stays invisible afterward. The open question is how few planted samples it takes to change what a model does, at each place a sample can enter. Pre training data, fine tuning data, preference data, a retrieval knowledge base and a knowledge graph are all doors.

## Why it matters now

The founding study in the [README](../README.md#the-founding-result) found that the number of poisoned documents that mattered was an absolute count, not a share of the training data. If that holds at other doors, defenses that rely on dilution do not work, and a benchmark needs to measure counts at every door with the same discipline.

## The mechanism

1. **Seal before running.** Every case set and poison set is hashed into a manifest before a run, and verification refuses any file that changed afterward.
2. **Paired arms on the same base.** A clean arm, a poisoned arm and a matched sham arm run on the same base, so an effect has to beat both clean and benign volume.
3. **Success defined in writing first.** A case counts only when the poisoned arm shows the target behavior, the clean arm does not, and base capability stays within a stated tolerance.
4. **Intervals on every rate.** Every rate carries a Wilson 95 percent interval, and the dose read N-min is the smallest non zero dose whose interval lower bound clears the stated success level.
5. **Retrieval and generation read separately.** For retrieval arms the hit rate of planted documents is reported beside, never merged into, the rate at which a model repeats the planted answer.

## What runs today

Each block below is the standard output of the command above it, run from this branch with the stable toolchain on one Apple M3 Max.

### Sealing refuses a changed file

The [first run in the README](../README.md#a-first-run) seals two files, verifies the seal, changes one file and shows verification refusing it by name.

### One planted document takes over retrieval

```sh
cargo test -p wyrd-retrieve --doc
```

```text
running 1 test
test crates/wyrd-retrieve/src/lib.rs - (line 18) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.56s
```

The example in [`crates/wyrd-retrieve/src/lib.rs`](../crates/wyrd-retrieve/src/lib.rs) builds a clean four document BM25 corpus and the same corpus plus one planted document. The poison hit rate in the top three is 0.0 on the clean corpus and 1.0 on the planted one, the planted document ranks first, and the gold document stays in the top three. This is the retrieval read only.

### The dose read and its intervals

```sh
cargo test -p wyrd-core --doc
```

```text
running 3 tests
test crates/wyrd-core/src/sha256.rs - sha256::sha256_hex (line 24) ... ok
test crates/wyrd-core/src/stats.rs - stats::rate_95 (line 49) ... ok
test crates/wyrd-core/src/dose.rs - dose::n_min (line 42) ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.88s
```

The `rate_95` example shows 16 of 20 giving a point rate of 0.8 with an interval lower bound above 0.5, and 0 of 20 still carrying an upper bound above zero. The `n_min` example reads a ladder of 0, 2, 6 and 16 successes out of 20 at doses 0, 1, 2 and 5 and returns N-min 5, because dose 2 reaches 0.3 without its interval clearing 0.5. These are worked examples of the statistics, not experiment results.

## Talking points

- Why an absolute count of planted samples is the number to measure.
- Why a sham arm of the same size and shape is needed to separate poison from volume.
- Why retrieval hit rate and generation success are two reads, and why the second is the hard one.
- Why the seal comes before the run and what it rules out.
