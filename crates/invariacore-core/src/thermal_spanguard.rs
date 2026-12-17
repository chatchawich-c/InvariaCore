//! Paper 96: Coupled Arrhenius Thermal-Runaway & Rayleigh Polarity-Flip Certifier (`#![no_std]`, Zero-Heap).
//!
//! Extends [`crate::span_guard::RayleighSpanGuard`] to temperature-dependent coercive stability
//! where Arrhenius thermal acceleration multiplies adversarial feedback coupling.

use crate::span_guard::{RayleighSpanGuard, SignedSheafPageRank, TriRegime};
use crate::R_GAS;
use core_ops::{CoreOpsError, SheafCsrView};

/// Certified coupled thermo-spectral regime report.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThermalSpanReport {
    pub regime: TriRegime,
    pub arrhenius_factor: f64,
    pub effective_rayleigh: f64,
    pub thermal_margin: f64,
    pub polarity_flipped: bool,
    pub davis_kahan_sin_theta: f64,
}

/// Dimensionless Arrhenius thermal gain `k(T) = exp(-(E_a / R) * (1 / T - 1 / T_ref))`.
#[inline]
pub fn arrhenius_gain(temp_k: f64, ea_j_mol: f64, t_ref_k: f64) -> f64 {
    let t = temp_k.max(1.0);
    let tr = t_ref_k.max(1.0);
    libm::exp(-(ea_j_mol / R_GAS) * (1.0 / t - 1.0 / tr))
}

/// Closed-form critical runaway temperature `T_crit` (Kelvin) where Arrhenius-amplified
/// adversarial coupling `c_base * k(T)` erodes the coercive Rayleigh margin `margin_base`,
/// inducing a polarity flip (`q(T_crit) = 0`). Returns `None` if thermal runaway is impossible.
#[inline]
pub fn critical_runaway_temp(
    t_ref_k: f64,
    ea_j_mol: f64,
    margin_base: f64,
    adversarial_coupling: f64,
) -> Option<f64> {
    if t_ref_k <= 0.0 || ea_j_mol <= 0.0 || margin_base <= 0.0 || adversarial_coupling <= 0.0 {
        return None;
    }
    let ratio = margin_base / adversarial_coupling;
    let inv_t = (1.0 / t_ref_k) - (R_GAS / ea_j_mol) * libm::log(ratio);
    if inv_t <= 0.0 || !inv_t.is_finite() {
        return None;
    }
    Some(1.0 / inv_t)
}

/// Certify coupled thermal-spectral Rayleigh stability quotient `q(T) = (r_num_base - c_adv * k(T) * r_den) / r_den`.
///
/// Combines Arrhenius thermal runaway acceleration with Paper 87 [`RayleighSpanGuard::certify_tri_regime`]
/// and Davis-Kahan perturbation sensitivity.
#[allow(clippy::too_many_arguments)]
pub fn certify_coupled_thermal_span(
    r_num_base: f64,
    r_den: f64,
    lam_max: f64,
    temp_k: f64,
    ea_j_mol: f64,
    t_ref_k: f64,
    adversarial_coupling: f64,
    spectral_gap: f64,
) -> ThermalSpanReport {
    let base_regime = RayleighSpanGuard::certify_tri_regime(r_num_base, r_den, lam_max);
    let k_t = arrhenius_gain(temp_k, ea_j_mol, t_ref_k);
    let penalty = adversarial_coupling.max(0.0) * k_t * r_den.max(0.0);
    let r_num_eff = r_num_base - penalty;
    let eff_regime = RayleighSpanGuard::certify_tri_regime(r_num_eff, r_den, lam_max);
    let eff_q = if r_den > 1e-12 && r_den.is_finite() && r_num_eff.is_finite() {
        r_num_eff / r_den
    } else {
        0.0
    };
    let polarity_flipped =
        base_regime == TriRegime::AlignedPositive && eff_regime == TriRegime::AdversarialNegative;
    let sin_theta = RayleighSpanGuard::sin_theta_bound(penalty / r_den.max(1e-12), spectral_gap);
    ThermalSpanReport {
        regime: eff_regime,
        arrhenius_factor: k_t,
        effective_rayleigh: eff_q,
        thermal_margin: eff_q,
        polarity_flipped,
        davis_kahan_sin_theta: sin_theta,
    }
}

/// Zero-Heap CSR coupled Rayleigh-thermal evaluation + Signed Sheaf PageRank contraction audit.
#[allow(clippy::too_many_arguments)]
pub fn audit_csr_thermal_spanguard(
    laplacian: &dyn SheafCsrView,
    x: &[f64],
    temp_k: f64,
    ea_j_mol: f64,
    t_ref_k: f64,
    adversarial_coupling: f64,
    teleport: &[f64],
    x_pr_out: &mut [f64],
    scratch_lx: &mut [f64],
    scratch_pr: &mut [f64],
) -> Result<(ThermalSpanReport, usize), CoreOpsError> {
    let n = laplacian.n_nodes();
    if n == 0
        || x.len() < n
        || teleport.len() < n
        || x_pr_out.len() < n
        || scratch_lx.len() < n
        || scratch_pr.len() < n
    {
        return Err(CoreOpsError::BufferTooSmall);
    }
    laplacian.matvec_laplacian(&x[..n], &mut scratch_lx[..n])?;
    let mut r_num = 0.0_f64;
    let mut r_den = 0.0_f64;
    for (&xi, &lxi) in x[..n].iter().zip(scratch_lx[..n].iter()) {
        r_num += xi * lxi;
        r_den += xi * xi;
    }
    let mut lam_max = 1.0_f64;
    let rp = laplacian.row_ptr();
    let w = laplacian.edge_weights();
    for pair in rp[..=n].windows(2) {
        let start = pair[0];
        let end = pair[1].min(w.len());
        let deg: f64 = w[start..end].iter().map(|&v| libm::fabs(v)).sum();
        if 2.0 * deg > lam_max {
            lam_max = 2.0 * deg;
        }
    }
    let report = certify_coupled_thermal_span(
        r_num,
        r_den,
        lam_max,
        temp_k,
        ea_j_mol,
        t_ref_k,
        adversarial_coupling,
        lam_max * 0.25,
    );
    let iters = SignedSheafPageRank::solve_contraction(
        laplacian.row_ptr(),
        laplacian.col_idx(),
        laplacian.edge_weights(),
        &teleport[..n],
        0.2,
        120,
        1e-10,
        &mut x_pr_out[..n],
        &mut scratch_pr[..n],
    );
    Ok((report, iters))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheaf_schrodinger::CellularSheafLaplacian;

    #[test]
    fn test_thm96_arrhenius_runaway_and_polarity_flip_threshold() {
        let t_ref = 300.0;
        let ea = 55_000.0;
        let q_base = 1.25;
        let c_adv = 0.20;
        let t_crit = critical_runaway_temp(t_ref, ea, q_base, c_adv).unwrap();
        assert!(t_crit > t_ref && t_crit < 450.0);

        // Below T_crit => remains AlignedPositive with positive margin
        let cold =
            certify_coupled_thermal_span(q_base, 1.0, 4.0, t_crit - 15.0, ea, t_ref, c_adv, 2.0);
        assert_eq!(cold.regime, TriRegime::AlignedPositive);
        assert!(!cold.polarity_flipped);
        assert!(cold.thermal_margin > 0.0);

        // Above T_crit => Arrhenius blowup induces polarity flip into AdversarialNegative
        let hot =
            certify_coupled_thermal_span(q_base, 1.0, 4.0, t_crit + 20.0, ea, t_ref, c_adv, 2.0);
        assert_eq!(hot.regime, TriRegime::AdversarialNegative);
        assert!(hot.polarity_flipped);
        assert!(hot.thermal_margin < 0.0);
        assert!(hot.effective_rayleigh < cold.effective_rayleigh);

        // CSR Zero-Heap integration test
        let row_ptr = [0usize, 1, 3, 4];
        let col_idx = [1usize, 0, 2, 1];
        let weights = [1.5, 1.5, 1.5, 1.5];
        let lap = CellularSheafLaplacian::from_csr(3, &row_ptr, &col_idx, &weights).unwrap();
        let x = [1.0, 0.0, -1.0];
        let tp = [0.5, 0.3, 0.2];
        let mut pr = [0.0; 3];
        let mut s1 = [0.0; 3];
        let mut s2 = [0.0; 3];
        let (rep_cool, it_cool) = audit_csr_thermal_spanguard(
            &lap, &x, 290.0, ea, t_ref, 0.2, &tp, &mut pr, &mut s1, &mut s2,
        )
        .unwrap();
        assert_eq!(rep_cool.regime, TriRegime::AlignedPositive);
        assert!(it_cool > 1 && it_cool <= 120);
    }
}
