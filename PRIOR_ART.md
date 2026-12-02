# Prior Art & Lineage

Crown is an original, from-scratch implementation (AGPL-3.0-or-later,
Copyright © 2026 Marc John Sawyer). No third-party code is included.
It stands, openly and by design, on a published research lineage:

## Graph construction (the `pq_vamana` builder)
The builder follows the published line of greedy graph construction with
α-threshold neighbor pruning:

- **NSG** — Fu, C., Xiang, C., Wang, C., Cai, D. *Fast Approximate Nearest
  Neighbor Search With The Navigating Spreading-out Graph.* VLDB 2019
  (arXiv 2017–2018). Public per-vertex search + α-RNG pruning +
  connectivity repair, predating later filings.
- **Vamana / DiskANN** — Subramanya, S. J., et al. *DiskANN: Fast Accurate
  Billion-point Nearest Neighbor Search on a Single Node.* NeurIPS 2019.

## Quantization
- **RaBitQ** — Gao, J., Long, C. *RaBitQ: Quantizing High-Dimensional
  Vectors with a Theoretical Error Bound for Approximate Nearest Neighbor
  Search.* SIGMOD 2024 (official reference library: Apache-2.0).
  Crown's estimator walk implements this published method independently.

## Memory layout (colocation arms, 2026-12)
The optional per-edge code-colocation layout (sequential instead of random
code fetches during the walk) implements a technique family published
openly since 2018–2019: NGT-QG (Matsui et al.), DiskANN's colocated
vector/adjacency layouts, and subsequent open work (Starling, SymphonyQG,
and others). Original implementation; no code taken from any of them.

## Statement
This project was released with prior-art awareness: a dated patent and
prior-art review (2026-12-02) accompanies the project's records, and the
lineage above is cited so that the public record shows what every
researcher should show — where the ideas come from, and that the code is
our own.
