# Contributing

Run `bash verify.sh` before proposing changes. Include a minimal reproducer for each behavioral fix. Update [tests/engine.rs](tests/engine.rs) and describe the effect on memory use and running time.

The graph is memory resident and edge costs are unsigned. Distances use 128-bit integers. Large deletion workloads may be better served by a fully dynamic index.
