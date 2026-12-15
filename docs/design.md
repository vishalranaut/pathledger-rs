# Graph algorithms

## Goal

Update routes after localized edge changes.

## Decision

Maintain distances from a fixed source over a directed graph. Each edge insertion or weight decrease seeds only an improved endpoint in the priority queue. Stale frontier entries are skipped and predecessor paths are rebuilt on demand. Increases and removals trigger a full refresh.

## Constraints

The graph is memory resident and edge costs are unsigned. Distances use 128-bit integers. Large deletion workloads may be better served by a fully dynamic index.

## Verification

Compare incremental distances with a Bellman–Ford reference as edge costs change. Exercise a zero-cost cycle. Run [the checks](../tests/engine.rs) with `bash verify.sh`. The optional `bash benchmark.sh` measures the full verification cycle, including tool startup and compilation where applicable.
