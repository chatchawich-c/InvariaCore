use alloc::vec;
use alloc::vec::Vec;
use libm::fabs;

#[derive(Clone, Copy, Debug)]
pub struct GraphEdge {
    pub u: usize,
    pub v: usize,
    pub weight: f64,
}

#[derive(Clone, Debug)]
pub struct DriftResult {
    pub common_mode: Vec<f64>,
    pub local_residual: Vec<f64>,
    pub max_common_shift: f64,
}

/// Layer 0 (P53): Graph Laplacian Heat Diffusion decoupling common-mode drift.
pub fn diffuse_common_mode(x: &[f64], edges: &[GraphEdge], tau: f64, steps: usize) -> DriftResult {
    let n = x.len();
    let mut curr = x.to_vec();
    let mut next = vec![0.0; n];
    let m = steps.max(1);
    let dt = tau / (m as f64);

    for _ in 0..m {
        next.copy_from_slice(&curr);
        for e in edges {
            let diff = e.weight * (curr[e.u] - curr[e.v]);
            next[e.u] -= dt * diff;
            next[e.v] += dt * diff;
        }
        core::mem::swap(&mut curr, &mut next);
    }

    let local_residual: Vec<f64> = x.iter().zip(&curr).map(|(&a, &b)| a - b).collect();
    let max_common_shift = curr.iter().fold(0.0_f64, |acc, &v| acc.max(fabs(v)));

    DriftResult {
        common_mode: curr,
        local_residual,
        max_common_shift,
    }
}
