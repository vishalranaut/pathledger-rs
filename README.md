# pathledger-rs

Update routes after localized edge changes.

Maintain distances from a fixed source over a directed graph. Each edge insertion or weight decrease seeds only an improved endpoint in the priority queue. Stale frontier entries are skipped and predecessor paths are rebuilt on demand. Increases and removals trigger a full refresh.

## Run the checks

Use Stable Rust with Cargo and rustfmt. From the repository root run the same checks as CI.

```sh
bash verify.sh
```

## Executable example

[Source](src/lib.rs) · [Full test suite](tests/engine.rs) · [Design decision](docs/design.md)

Compare incremental distances with a Bellman–Ford reference as edge costs change. Exercise a zero-cost cycle. The following example is the full contents of `tests/engine.rs`.

```rust
use pathledger_rs::*;
#[test]
fn compare_bellman_ford() {
    let mut g = Routes::new(9, 0);
    let mut edges = [[None; 9]; 9];
    for i in 0..300 {
        let (a, b) = (i % 9, (i / 9) % 9);
        let w = if i % 7 == 0 {
            None
        } else {
            Some((i % 11) as u64)
        };
        edges[a][b] = w;
        g.set(a, b, w);
        let mut d = [u128::MAX; 9];
        d[0] = 0;
        for _ in 0..9 {
            for u in 0..9 {
                for v in 0..9 {
                    if let Some(w) = edges[u][v] {
                        d[v] = d[v].min(d[u].saturating_add(w as u128))
                    }
                }
            }
        }
        for j in 0..9 {
            assert_eq!(g.path(j).map(|p| p.0).unwrap_or(u128::MAX), d[j])
        }
    }
}
#[test]
fn zero_cycle() {
    let mut g = Routes::new(3, 0);
    g.set(0, 1, Some(0));
    g.set(1, 0, Some(0));
    assert_eq!(g.path(1).unwrap().1, [0, 1]);
    g.set(0, 1, None);
    assert!(g.path(1).is_none())
}
```

## Limits

The graph is memory resident and edge costs are unsigned. Distances use 128-bit integers. Large deletion workloads may be better served by a fully dynamic index.

## Further work

Add time-dependent costs. See [contribution notes](CONTRIBUTING.md) and [license](LICENSE).
