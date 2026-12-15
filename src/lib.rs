use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap},
};
pub struct Routes {
    source: usize,
    adj: Vec<BTreeMap<usize, u64>>,
    dist: Vec<u128>,
    prev: Vec<usize>,
}
impl Routes {
    pub fn new(n: usize, source: usize) -> Self {
        assert!(source < n);
        let mut d = vec![u128::MAX; n];
        d[source] = 0;
        Self {
            source,
            adj: vec![BTreeMap::new(); n],
            dist: d,
            prev: vec![source; n],
        }
    }
    pub fn set(&mut self, u: usize, v: usize, cost: Option<u64>) {
        assert!(u < self.adj.len() && v < self.adj.len());
        let old = if let Some(c) = cost {
            self.adj[u].insert(v, c)
        } else {
            self.adj[u].remove(&v)
        };
        if old == cost {
            return;
        }
        let mut queue = BinaryHeap::new();
        if cost.is_none() || old.is_some_and(|x| cost.unwrap() > x) {
            self.dist.fill(u128::MAX);
            self.dist[self.source] = 0;
            queue.push(Reverse((0, self.source)))
        } else if let Some(nd) = self.dist[u].checked_add(cost.unwrap() as u128) {
            if nd < self.dist[v] {
                self.dist[v] = nd;
                self.prev[v] = u;
                queue.push(Reverse((nd, v)))
            }
        }
        while let Some(Reverse((d, i))) = queue.pop() {
            if d != self.dist[i] {
                continue;
            }
            for (&j, &w) in &self.adj[i] {
                let nd = d + w as u128;
                if nd < self.dist[j] {
                    self.dist[j] = nd;
                    self.prev[j] = i;
                    queue.push(Reverse((nd, j)))
                }
            }
        }
    }
    pub fn path(&self, mut v: usize) -> Option<(u128, Vec<usize>)> {
        let d = *self.dist.get(v)?;
        if d == u128::MAX {
            return None;
        }
        let mut path = vec![v];
        while v != self.source {
            v = self.prev[v];
            path.push(v)
        }
        path.reverse();
        Some((d, path))
    }
}
