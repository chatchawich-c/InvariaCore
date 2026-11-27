//! Spectral Random Matrix Theory (RMT) diagnostics using `faer`.
//!
//! Computes:
//! - Spectral Zeta function $\zeta_L(s) = \sum_{\lambda_i > 0} \lambda_i^{-s}$
//! - Zeta-regularized log-determinant $\log \det_\zeta(L) = \sum_{\lambda_i > 0} \ln \lambda_i$
//! - Wigner-GUE vs Poisson level-spacing KL divergence for adversarial resonance detection.

use faer::Mat;
use std::f64::consts::PI;

/// Compute eigenvalues of a symmetric matrix in ascending order using `faer`.
pub fn symmetric_eigenvalues(matrix: &[Vec<f64>]) -> Vec<f64> {
    let n = matrix.len();
    if n == 0 {
        return Vec::new();
    }
    let mat = Mat::from_fn(n, n, |i, j| matrix[i][j]);
    let eig = mat.selfadjoint_eigendecomposition(faer::Side::Lower);
    eig.s().column_vector().iter().copied().collect()
}

/// Spectral zeta function $\zeta_L(s) = \sum_{\lambda_i > \epsilon} \lambda_i^{-s}$.
pub fn spectral_zeta(eigenvalues: &[f64], s: f64) -> f64 {
    eigenvalues
        .iter()
        .filter(|&&lam| lam > 1e-9)
        .map(|&lam| lam.powf(-s))
        .sum()
}

/// Zeta-regularized log-determinant $\log \det_\zeta(L) = \sum_{\lambda_i > \epsilon} \ln(\lambda_i)$.
pub fn log_det_zeta(eigenvalues: &[f64]) -> f64 {
    eigenvalues
        .iter()
        .filter(|&&lam| lam > 1e-9)
        .map(|&lam| lam.ln())
        .sum()
}

/// Wigner-GUE surmise density $p_{\mathrm{GUE}}(s) = \frac{32}{\pi^2} s^2 \exp(-4 s^2 / \pi)$.
#[inline]
pub fn wigner_gue_pdf(s: f64) -> f64 {
    let s_pos = s.max(0.0);
    (32.0 / (PI * PI)) * s_pos * s_pos * (-4.0 * s_pos * s_pos / PI).exp()
}

/// Poisson level-spacing density $p_{\mathrm{Poisson}}(s) = \exp(-s)$.
#[inline]
pub fn poisson_pdf(s: f64) -> f64 {
    (-s.max(0.0)).exp()
}

/// Mean log-likelihood ratio (empirical GUE vs Poisson) on unfolded positive eigenvalue spacings.
/// Positive values indicate Wigner-GUE repulsion; negative values indicate Poisson clustering.
pub fn wigner_gue_vs_poisson_score(eigenvalues: &[f64]) -> f64 {
    let mut pos: Vec<f64> = eigenvalues.iter().copied().filter(|&x| x > 1e-9).collect();
    pos.sort_by(|a, b| a.total_cmp(b));
    if pos.len() < 3 {
        return 0.0;
    }
    let raw_spacings: Vec<f64> = pos.windows(2).map(|w| (w[1] - w[0]).max(1e-9)).collect();
    let mean_s: f64 = raw_spacings.iter().sum::<f64>() / (raw_spacings.len() as f64);
    if mean_s <= 1e-12 {
        return 0.0;
    }
    let mut llr = 0.0;
    for &sp in &raw_spacings {
        let s = sp / mean_s;
        let p_gue = wigner_gue_pdf(s).max(1e-15);
        let p_poi = poisson_pdf(s).max(1e-15);
        llr += (p_gue / p_poi).ln();
    }
    llr / (raw_spacings.len() as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spectral_rmt_zeta_and_gue() {
        let lap = vec![
            vec![2.0, -1.0, 0.0, -1.0],
            vec![-1.0, 2.0, -1.0, 0.0],
            vec![0.0, -1.0, 2.0, -1.0],
            vec![-1.0, 0.0, -1.0, 2.0],
        ];
        let eigs = symmetric_eigenvalues(&lap);
        assert_eq!(eigs.len(), 4);
        let zeta_1 = spectral_zeta(&eigs, 1.0);
        let log_det = log_det_zeta(&eigs);
        assert!(zeta_1 > 0.0);
        assert!(log_det.is_finite());
        let score = wigner_gue_vs_poisson_score(&[1.0, 2.2, 3.8, 5.1, 6.9]);
        assert!(score.is_finite());
    }
}
