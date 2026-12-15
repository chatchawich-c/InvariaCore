#![allow(clippy::needless_range_loop, clippy::too_many_arguments)]
//! Paper 87: Rayleigh Span Guard (Tri-Regime Sign Soundness) & Matrix-Free Signed Sheaf PageRank (#![no_std], Zero-Heap).

/// Tri-Regime classification of the sheaf quadratic Rayleigh form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriRegime {
    AlignedPositive,
    AmbiguousSpan,
    AdversarialNegative,
}

/// Paper 87 Rayleigh Span Guard with Davis-Kahan eigenspace sin(Theta) perturbation bound.
pub struct RayleighSpanGuard;

impl RayleighSpanGuard {
    /// Certify whether the Rayleigh quotient `r_num / r_den` lies strictly in the aligned
    /// positive regime, negative adversarial regime, or ambiguous near-null span relative to `lam_max`.
    #[inline]
    pub fn certify_tri_regime(r_num: f64, r_den: f64, lam_max: f64) -> TriRegime {
        if !r_num.is_finite() || !r_den.is_finite() || !lam_max.is_finite() || r_den <= 1e-12 {
            return TriRegime::AmbiguousSpan;
        }
        let q = r_num / r_den;
        let tol = 0.05 * libm::fabs(lam_max).max(1e-6);
        if q >= tol {
            TriRegime::AlignedPositive
        } else if q <= -tol {
            TriRegime::AdversarialNegative
        } else {
            TriRegime::AmbiguousSpan
        }
    }

    /// Davis-Kahan `sin(Theta) <= min(1, ||R|| / spectral_gap)` perturbation bound.
    #[inline]
    pub fn sin_theta_bound(residual_norm: f64, spectral_gap: f64) -> f64 {
        if !residual_norm.is_finite() || !spectral_gap.is_finite() || spectral_gap <= 1e-12 {
            return 1.0;
        }
        (libm::fabs(residual_norm) / spectral_gap).clamp(0.0, 1.0)
    }
}

/// Matrix-free CSR Signed Sheaf PageRank Banach contraction solver (`#![no_std]`, Zero-Heap).
pub struct SignedSheafPageRank;

impl SignedSheafPageRank {
    /// Solve `x = alpha * teleport + (1 - alpha) * S x` where `S` is L1-row-normalized from
    /// CSR `(row_ptr, col_idx, signed_weights)`. Contraction factor `(1 - alpha) < 1` guarantees
    /// geometric convergence without heap allocations (`scratch.len() >= x_out.len()`).
    pub fn solve_contraction(
        row_ptr: &[usize],
        col_idx: &[usize],
        signed_weights: &[f64],
        teleport: &[f64],
        alpha: f64,
        max_iter: usize,
        tol: f64,
        x_out: &mut [f64],
        scratch: &mut [f64],
    ) -> usize {
        let n = teleport.len();
        if n == 0
            || row_ptr.len() < n + 1
            || x_out.len() < n
            || scratch.len() < n
            || col_idx.len() != signed_weights.len()
        {
            return 0;
        }
        let a = alpha.clamp(1e-4, 0.9999);
        x_out[..n].copy_from_slice(&teleport[..n]);

        let mut iters = 0usize;
        for iter in 0..max_iter.max(1) {
            iters = iter + 1;
            let mut max_diff = 0.0_f64;
            for i in 0..n {
                let start = row_ptr[i];
                let end = row_ptr[i + 1].min(col_idx.len());
                let mut abs_sum = 0.0_f64;
                for idx in start..end {
                    abs_sum += libm::fabs(signed_weights[idx]);
                }
                let mut acc = 0.0_f64;
                if abs_sum > 1e-15 {
                    for idx in start..end {
                        let j = col_idx[idx];
                        if j < n {
                            acc += (signed_weights[idx] / abs_sum) * x_out[j];
                        }
                    }
                }
                let next_i = a * teleport[i] + (1.0 - a) * acc;
                scratch[i] = next_i;
                let diff = libm::fabs(next_i - x_out[i]);
                if diff > max_diff {
                    max_diff = diff;
                }
            }
            x_out[..n].copy_from_slice(&scratch[..n]);
            if max_diff <= tol {
                break;
            }
        }
        iters
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tri_regime_sign_soundness_and_signed_pagerank_contraction() {
        assert_eq!(
            RayleighSpanGuard::certify_tri_regime(0.8, 1.0, 2.0),
            TriRegime::AlignedPositive
        );
        assert_eq!(
            RayleighSpanGuard::certify_tri_regime(-0.8, 1.0, 2.0),
            TriRegime::AdversarialNegative
        );
        assert_eq!(
            RayleighSpanGuard::certify_tri_regime(0.01, 1.0, 2.0),
            TriRegime::AmbiguousSpan
        );
        assert_eq!(
            RayleighSpanGuard::certify_tri_regime(1.0, 0.0, 2.0),
            TriRegime::AmbiguousSpan
        );
        assert!((RayleighSpanGuard::sin_theta_bound(0.1, 0.5) - 0.2).abs() < 1e-12);

        // Signed 3-node ring CSR with negative adversarial edge on (1->2)
        let row_ptr = [0usize, 1, 2, 3];
        let col_idx = [1usize, 2, 0];
        let weights = [1.0, -0.8, 1.0];
        let teleport = [1.0, 0.0, 0.0];
        let mut x = [0.0_f64; 3];
        let mut scratch = [0.0_f64; 3];
        let iters = SignedSheafPageRank::solve_contraction(
            &row_ptr,
            &col_idx,
            &weights,
            &teleport,
            0.2,
            200,
            1e-11,
            &mut x,
            &mut scratch,
        );
        assert!(iters > 1 && iters < 200);
        // Verify fixed-point equation residual
        let s0 = x[1];
        let s1 = -x[2];
        let s2 = x[0];
        assert!((x[0] - (0.2 + 0.8 * s0)).abs() < 1e-9);
        assert!((x[1] - (0.8 * s1)).abs() < 1e-9);
        assert!((x[2] - (0.8 * s2)).abs() < 1e-9);
    }
}
