//! High-Breakdown Spatial-Rank (L1) Sheaf + Theil-Sen Coboundary + Conformal Rank.

pub use crate::sheaf_schrodinger::CellularSheafLaplacian;
use core_nonparam::theil_sen::fast_theil_sen;

/// Fit robust Theil-Sen coboundary map `(slope, intercept)` on edge `(u -> v)` (`29.29%` breakdown).
pub fn fit_theil_sen_edge(x_u: &[f64], x_v: &[f64]) -> (f64, f64) {
    fast_theil_sen(x_u, x_v)
}

/// Compute L1 Spatial-Rank Sheaf Energy `E_1(x) = sum_e |x_v - (slope * x_u + intercept)|`.
pub fn l1_sheaf_energy(edges: &[(usize, usize, f64, f64)], state: &[f64]) -> f64 {
    let mut energy = 0.0;
    for &(u, v, slope, intercept) in edges {
        if u < state.len() && v < state.len() {
            energy += libm::fabs(state[v] - (slope * state[u] + intercept));
        }
    }
    energy
}

/// Block-exchangeable Conformal Rank p-value `(1 + #{s_cal >= s_test}) / (n_cal + 1)`.
pub fn conformal_rank_pvalue(cal_scores: &[f64], test_score: f64) -> f64 {
    let n = cal_scores.len();
    let count = cal_scores.iter().filter(|&&s| s >= test_score).count();
    ((1 + count) as f64) / ((n + 1) as f64)
}
