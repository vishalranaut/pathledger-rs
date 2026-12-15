use pathledger_rs::*;
#[test]
fn path_edges_match_reported_distance() {
    let mut state = 70u64;
    let mut rand = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state >> 32) as usize
    };
    let mut routes = Routes::new(24, 11);
    let mut graph = [[None; 24]; 24];
    for _ in 0..5000 {
        let (a, b) = (rand() % 24, rand() % 24);
        let cost = match rand() % 6 {
            0 => None,
            1 => Some(u64::MAX),
            _ => Some((rand() % 9) as u64),
        };
        graph[a][b] = cost;
        routes.set(a, b, cost);
        for k in 0..24 {
            if let Some((d, nodes)) = routes.path(k) {
                assert!(nodes.len() <= 24);
                assert_eq!(nodes.first(), Some(&11));
                assert_eq!(nodes.last(), Some(&k));
                let total: u128 = nodes
                    .windows(2)
                    .map(|p| graph[p[0]][p[1]].unwrap() as u128)
                    .sum();
                assert_eq!(total, d);
            }
        }
    }
}
