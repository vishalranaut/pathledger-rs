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

#[test]
fn wide_cost_survives_rerouting() {
    let mut g = Routes::new(3, 0);
    g.set(0, 1, Some(u64::MAX));
    g.set(1, 2, Some(1));
    g.set(0, 2, Some(7));
    assert_eq!(g.path(2), Some((7, vec![0, 2])));
    g.set(0, 2, None);
    let cost = u128::from(u64::MAX) + 1;
    assert_eq!(g.path(2), Some((cost, vec![0, 1, 2])));
}
