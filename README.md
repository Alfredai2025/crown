# Crown

A single-core graph-ANN engine: a 2-bit-per-dimension estimator walk over a
Vamana-class graph, with exact f32 re-ranking of the candidate pool.

Crown is the engine of the measurement campaign published as:

- **Paper** — *The Walk Found Nine in Ten: A Measured Containment Gap in
  Single-Core Graph Vector Search* — https://doi.org/10.5281/zenodo.24564220
- **Errata & Addendum** — https://doi.org/10.5281/zenodo.24578737

**Headline numbers** (yahoo-minilm-384-normalized, 677,305 × 384, single core,
recall@100 under the standard re-rank configuration): **0.9160** at ef160 and
**0.9689** at ef256 (pool recall 0.9920 at ef512) — reproduced bit-exactly by an independent harness (VIBE's
own pipeline) from this repository's build recipe. The campaign's central
observation: the 2-bit estimator *finds* up to 0.9920 of the true neighbors (pool
recall at ef512) but *ranks* only ~0.81 into the top-100; exact re-ranking of the pool
recovers finding as ranking, exactly (proof in the errata).

## Prior art & lineage

Crown is an original implementation of a published research lineage:
construction follows the **NSG (2018) → Vamana/DiskANN (2019)** line, the
estimator walk implements the published **RaBitQ (2024)** method, and the
optional code-colocation layout implements the openly published
**NGT-QG / DiskANN-line** technique family. No third-party code is
included. See [PRIOR_ART.md](PRIOR_ART.md) for full citations.

## Build

```
cargo build --release
```

Two binaries: `crown` (the query engine) and `pq_vamana` (the graph builder).

## Reproduce the index (yahoo-minilm-384-normalized)

1. Download the dataset (VIBE: https://github.com/vector-index-bench/vibe) —
   file `yahoo-minilm-384-normalized.hdf5`; extract `train` to raw f32
   (`train.f32`, 677305 × 384 float32):
   `python3 -c "import h5py; h5py.File('yahoo-minilm-384-normalized.hdf5','r')['train'][:].astype('float32').tofile('train.f32')"`
   (needs `numpy` + `h5py`; `mkdir -p <out_dir>` before step 2).
2. Prepare codes + metadata:

```
python3 python/fit_prep.py train.f32 <out_dir> 677305 384
```

3. Build the graph (the reference recipe — env is the recipe):

```
YP_PRUNE_MODE=f32 YP_L=400 YP_ALPHA_MILLI=1050 YP_NBUILD=677305 YP_GF_NNDK=0 \
  ./target/release/pq_vamana <out_dir>/pq_codes.u8 <out_dir>/pq_meta.json \
  train.f32 <out_dir>/graph_crown_t.ypfl
```

**Reproduction gate:** the built graph must fingerprint to
`edge_fnv = 232f16ac03727ae1` (printed at build completion) — bit-exact
across aarch64 and x86-64 (verified on Apple M3 and Intel Xeon-class VMs).

## Query

`crown` runs from a data directory (`YP_DATA_DIR`) containing the graph,
codes (`codes2bit.u8`, `dec_norm2.f32`, `est_meta.json`, `rot_P.f32`) and the
payload (the train file). Modes: `query` (batched id emission; `QUERY_IN` =
raw f32 queries, `K_OUT`, `EF`, `RERANK=1`) and `serve` (persistent
stdin/stdout server for harness integration). For `RERANK=1`, the data
directory must also contain `payload_677k.f32` — a copy of (or symlink to)
`train.f32`.

## License

Apache License 2.0 (see LICENSE). The Apache License does not grant any
rights to the Yellow Phoenix trademark.

© 2026 Marc John Sawyer · ORCID 0009-0005-5257-756X · Yellow Phoenix™ is a
trademark of the author.
