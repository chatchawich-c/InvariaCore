//! Sheaf-Schrodinger Localization Operator (H_F = L_F + V) with Zero-Copy CSR Sheaf Laplacian View.

use alloc::vec;
use alloc::vec::Vec;
use core_ops::{CoreOpsError, MatrixFreeOp, SheafCsrView};

/// Pure-slice `#![no_std]` Zero-Copy CSR view of a weighted cellular sheaf Laplacian `L`.
///
/// Represents symmetric off-diagonal adjacency `(row_ptr, col_idx, edge_weights)` where each edge
/// weight `w_{ij}` defines `(L x)_i = sum_{j in N(i)} w_{ij} (x_i - x_j)`.
#[derive(Clone, Copy, Debug)]
pub struct CellularSheafLaplacian<'a> {
    n_nodes: usize,
    row_ptr: &'a [usize],
    col_idx: &'a [usize],
    edge_weights: &'a [f64],
}

impl<'a> CellularSheafLaplacian<'a> {
    /// Validate and construct a Zero-Copy CSR view without any heap allocation.
    pub fn from_csr(
        n_nodes: usize,
        row_ptr: &'a [usize],
        col_idx: &'a [usize],
        edge_weights: &'a [f64],
    ) -> Result<Self, CoreOpsError> {
        if row_ptr.len() < n_nodes + 1 || col_idx.len() != edge_weights.len() {
            return Err(CoreOpsError::InvalidDimension);
        }
        if n_nodes > 0 && row_ptr[n_nodes] > col_idx.len() {
            return Err(CoreOpsError::InvalidDimension);
        }
        Ok(Self {
            n_nodes,
            row_ptr,
            col_idx,
            edge_weights,
        })
    }

    #[inline]
    fn checked_matvec(&self, x: &[f64], out: &mut [f64]) -> Result<(), CoreOpsError> {
        if x.len() < self.n_nodes || out.len() < self.n_nodes {
            return Err(CoreOpsError::BufferTooSmall);
        }
        for (i, dst) in out[..self.n_nodes].iter_mut().enumerate() {
            let start = self.row_ptr[i];
            let end = self.row_ptr[i + 1].min(self.col_idx.len());
            let mut acc = 0.0_f64;
            for idx in start..end {
                let j = self.col_idx[idx];
                if j < self.n_nodes && j != i {
                    acc += self.edge_weights[idx] * (x[i] - x[j]);
                }
            }
            *dst = acc;
        }
        Ok(())
    }
}

impl MatrixFreeOp for CellularSheafLaplacian<'_> {
    fn dim(&self) -> usize {
        self.n_nodes
    }

    fn matvec(&self, x: &[f64], out: &mut [f64]) {
        let _ = self.checked_matvec(x, out);
    }
}

impl SheafCsrView for CellularSheafLaplacian<'_> {
    fn n_nodes(&self) -> usize {
        self.n_nodes
    }

    fn row_ptr(&self) -> &[usize] {
        self.row_ptr
    }

    fn col_idx(&self) -> &[usize] {
        self.col_idx
    }

    fn edge_weights(&self) -> &[f64] {
        self.edge_weights
    }

    fn matvec_laplacian(&self, x: &[f64], out: &mut [f64]) -> Result<(), CoreOpsError> {
        self.checked_matvec(x, out)
    }
}

/// Shifted inverse power iteration localization over an arbitrary `#![no_std]` [`SheafCsrView`].
pub fn sheaf_schrodinger_localize_csr(
    laplacian: &dyn SheafCsrView,
    v_pot: &[f64],
) -> Result<(f64, Vec<f64>), CoreOpsError> {
    let n_nodes = laplacian.n_nodes();
    if n_nodes == 0 {
        return Ok((0.0, Vec::new()));
    }
    let row_ptr = laplacian.row_ptr();
    let weights = laplacian.edge_weights();
    let mut max_diag = 1.0_f64;
    for i in 0..n_nodes {
        let start = row_ptr[i];
        let end = row_ptr[i + 1].min(weights.len());
        let deg: f64 = weights[start..end].iter().map(|&w| libm::fabs(w)).sum();
        let vi = v_pot.get(i).copied().unwrap_or(0.0).max(0.0);
        let bound = 2.0 * deg + vi;
        if bound > max_diag {
            max_diag = bound;
        }
    }
    let sigma = max_diag + 1.0;
    let mut psi = vec![1.0 / libm::sqrt(n_nodes as f64); n_nodes];
    let mut l_psi = vec![0.0_f64; n_nodes];
    let mut next = vec![0.0_f64; n_nodes];
    let mut lambda_0 = 0.0_f64;

    for _ in 0..40 {
        laplacian.matvec_laplacian(&psi, &mut l_psi)?;
        for i in 0..n_nodes {
            let vi = v_pot.get(i).copied().unwrap_or(0.0).max(0.0);
            let h_psi = l_psi[i] - vi * psi[i];
            next[i] = sigma * psi[i] - h_psi;
        }
        let norm = libm::sqrt(next.iter().map(|&x| x * x).sum::<f64>()).max(1e-12);
        for (dst, &v) in psi.iter_mut().zip(next.iter()) {
            *dst = v / norm;
        }
        laplacian.matvec_laplacian(&psi, &mut l_psi)?;
        let mut rq = 0.0_f64;
        for i in 0..n_nodes {
            let vi = v_pot.get(i).copied().unwrap_or(0.0).max(0.0);
            rq += psi[i] * (l_psi[i] - vi * psi[i]);
        }
        lambda_0 = rq;
    }

    let weight = if lambda_0 < 0.0 {
        libm::fabs(lambda_0)
    } else {
        0.0
    };
    let scores: Vec<f64> = psi.iter().map(|&p| weight * p * p).collect();
    Ok((lambda_0, scores))
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cellular_sheaf_csr_implements_matrix_free_and_csr_view() {
        // 3-node path 0 --(2.0)-- 1 --(1.5)-- 2
        let row_ptr = [0usize, 1, 3, 4];
        let col_idx = [1usize, 0, 2, 1];
        let weights = [2.0, 2.0, 1.5, 1.5];
        let lap = CellularSheafLaplacian::from_csr(3, &row_ptr, &col_idx, &weights).unwrap();

        let op: &dyn MatrixFreeOp = &lap;
        let view: &dyn SheafCsrView = &lap;
        assert_eq!(op.dim(), 3);
        assert_eq!(view.n_nodes(), 3);

        // Constant vector lies in ker(L)
        let ones = [3.5, 3.5, 3.5];
        let mut out_a = [0.0; 3];
        let mut out_b = [0.0; 3];
        op.matvec(&ones, &mut out_a);
        view.matvec_laplacian(&ones, &mut out_b).unwrap();
        assert!(out_a.iter().all(|&v| libm::fabs(v) < 1e-13));
        assert_eq!(out_a, out_b);

        // Non-constant signal matches dense parity localization
        let (lam_dense, _) =
            sheaf_schrodinger_localize(3, &[(0, 1, 2.0), (1, 2, 1.5)], &[4.0, 0.0, 0.0]);
        let (lam_csr, scores_csr) = sheaf_schrodinger_localize_csr(&lap, &[4.0, 0.0, 0.0]).unwrap();
        assert!(libm::fabs(lam_dense - lam_csr) < 1e-6);
        assert!(scores_csr[0] > scores_csr[1] && scores_csr[1] >= scores_csr[2]);
    }
}
