//! Sheaf-Schrodinger Localization Operator (H_F = L_F + V) with Sheaf-Agmon localization.

use alloc::vec;
use alloc::vec::Vec;

/// Compute scalar Sheaf-Schrodinger bound-state localization scores `s_i` for each node
/// given edges `(u, v, w_uv)` and unsupervised physical residual potentials `v_pot` (`v_i >= 0`).
/// Uses shifted inverse power iteration to extract the lowest-energy localized mode.
pub fn sheaf_schrodinger_localize(
    n_nodes: usize,
    edges: &[(usize, usize, f64)],
    v_pot: &[f64],
) -> (f64, Vec<f64>) {
    if n_nodes == 0 {
        return (0.0, Vec::new());
    }
    let mut h_mat = vec![0.0f64; n_nodes * n_nodes];
    for &(u, v, w) in edges {
        if u < n_nodes && v < n_nodes && u != v {
            h_mat[u * n_nodes + u] += w;
            h_mat[v * n_nodes + v] += w;
            h_mat[u * n_nodes + v] -= w;
            h_mat[v * n_nodes + u] -= w;
        }
    }
    for i in 0..n_nodes.min(v_pot.len()) {
        h_mat[i * n_nodes + i] -= v_pot[i].max(0.0);
    }

    // Power iteration on (sigma*I - H_F) to find smallest eigenvalue lambda_0 and eigenvector psi_0
    let mut max_diag = 1.0f64;
    for i in 0..n_nodes {
        let row_sum: f64 = (0..n_nodes)
            .map(|j| libm::fabs(h_mat[i * n_nodes + j]))
            .sum();
        if row_sum > max_diag {
            max_diag = row_sum;
        }
    }
    let sigma = max_diag + 1.0;
    let mut psi = vec![1.0 / libm::sqrt(n_nodes as f64); n_nodes];
    let mut next = vec![0.0f64; n_nodes];
    let mut lambda_0 = 0.0;

    for _ in 0..40 {
        for i in 0..n_nodes {
            let mut h_psi = 0.0;
            for j in 0..n_nodes {
                h_psi += h_mat[i * n_nodes + j] * psi[j];
            }
            next[i] = sigma * psi[i] - h_psi;
        }
        let norm = libm::sqrt(next.iter().map(|&x| x * x).sum::<f64>()).max(1e-12);
        for i in 0..n_nodes {
            psi[i] = next[i] / norm;
        }
        let mut rq = 0.0;
        for i in 0..n_nodes {
            let mut row_dot = 0.0;
            for j in 0..n_nodes {
                row_dot += h_mat[i * n_nodes + j] * psi[j];
            }
            rq += psi[i] * row_dot;
        }
        lambda_0 = rq;
    }

    let weight = if lambda_0 < 0.0 {
        libm::fabs(lambda_0)
    } else {
        0.0
    };
    let scores: Vec<f64> = psi.iter().map(|&p| weight * p * p).collect();
    (lambda_0, scores)
}
