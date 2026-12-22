# GNN-001 Cora Substrate & Reference Parity Record

Status: **Cora loader and PyTorch Geometric parity bar discharged (2026-11-27).** Full sealed GNN-001 ladder runs remain pending a versioned Cora poison-list manifest and seal record.

## Dataset Facts (Planetoid Cora, Verified from Disk)

The dependency-free Python-2-era Planetoid pickle loader (`wyrd-graph::planetoid`, loader version `wyrd-graph planetoid v1`) loads all eight Cora artifact files directly in pure Rust with zero Python runtime dependency:

- **Nodes**: `2,708`
- **Feature width**: `1,433`
- **Standard splits**: `140` train / `500` validation / `1,000` test
- **Unique undirected edges**: `5,278` (the widely cited `5,429` figure in literature counts duplicate listings inside the source adjacency dictionary)
- **Label histogram**: `351, 217, 418, 818, 426, 298, 180` across the 7 classes

## Loader Validation Details

Two format behaviors of the Python-2-era Planetoid pickle stream are handled explicitly:

1. NumPy `dtype` objects receive a `BUILD` state carrying byte-order refinement, validated rather than discarded.
2. Protocol 2 carries raw array bytes through a latin-1 string path, decoded back per code point.
3. Test-block row ordering matches both Kipf's `gcn/utils.py` and PyTorch Geometric's `Planetoid` reader: the row stored at the `j`-th smallest test ID maps to the `j`-th test ID in file order.
4. Safety invariants: CSR `indptr` monotonicity is asserted, mutable memo snapshots are rejected after mutation opcodes, and `NaN` label rows are rejected rather than diverging from reference `argmax`.

## Analytic Gradient Verification

`wyrd-graph::gcn` implements a hand-derived two-layer Graph Convolutional Network in pure Rust:

- Substrate spike (`docs/SPIKES.md`): max relative error against central finite differences **`5.59e-8`** (`< 1e-4` bar).
- `wyrd doctor` preflight check: max relative error **`1.85e-9`** (`< 1e-4` bar).

## PyTorch Geometric Parity Run (2026-11-27)

Run against byte-identical copies of the Cora files under the pinned recipe:

| Implementation | Environment | Test Accuracy (Run 1) | Test Accuracy (Run 2) |
| --- | --- | --- | --- |
| PyTorch Geometric GCN example | `torch 2.15.0+cpu`, `torch_geometric 2.8.1` (unseeded) | `0.8030` | `0.8200` |
| `wyrd-graph::gcn` | Pure Rust, pinned recipe | `0.8070` | `0.8030` |

Both `wyrd-graph` runs fall within the pre-registered 2-percentage-point parity bar against both PyG runs.

## Remaining Open Items for Full GNN-001 Seal

1. Adopt the versioned Cora poison-list and sham-list manifest with generator version and SHA-256 hashes (the offline synthetic poisoning engine already lives in `wyrd-graph::poison`).
2. Pre-register the single `N-min` rule and `F3` success definition in the GNN-001 seal record, drawing Arm S sham labels from the clean label distribution.
3. Execute and seal the full Cora injection and label-flip ladders.
