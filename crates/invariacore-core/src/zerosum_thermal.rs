//! Paper 97: Zero-Sum Thermal Convexity Damage Paradox Dual Bounds (`#![no_std]`, Zero-Heap).
//!
//! Builds on [`crate::antipodal_coincidence::zero_sum_antipodal_energy`]: even when paired
//! antipodal channels cancel identically (`delta_a + delta_b == 0` -> zero linear residual),
//! strict convexity of Arrhenius rate `f(T) = exp(-(E_a / R) * (1 / T - 1 / T_ref))`
//! guarantees strictly positive net damage excess `0.5 * (f(T_0 + d) + f(T_0 - d)) - f(T_0) > 0`.

use crate::antipodal_coincidence::zero_sum_antipodal_energy;
use crate::R_GAS;
use core_ops::CoreOpsError;

/// Arrhenius scalar hazard rate and its exact second temperature derivative `f''(T)`.
#[inline]
pub fn arrhenius_rate_and_second_deriv(temp_k: f64, ea_j_mol: f64, t_ref_k: f64) -> (f64, f64) {
    let t = temp_k.max(1.0);
    let tr = t_ref_k.max(1.0);
    let beta = ea_j_mol / R_GAS;
    let f = libm::exp(-beta * (1.0 / t - 1.0 / tr));
    // f'(T) = f(T) * beta / T^2; f''(T) = f(T) * beta * (beta - 2 T) / T^4
    let f_dd = f * beta * (beta - 2.0 * t) / (t * t * t * t);
    (f, f_dd)
}

/// Paper 97 Theorem 97.1: Dual lower/exact/upper bounds on antipodal thermal convexity excess
/// `E_therm(delta) = 0.5 * (f(T_0 + delta) + f(T_0 - delta)) - f(T_0)` over `[-delta_max, +delta_max]`.
///
/// Requires the strictly convex Arrhenius domain `T_0 + |delta| < E_a / (2 R)`.
pub fn zerosum_convexity_dual_bounds(
    t0_k: f64,
    delta_k: f64,
    ea_j_mol: f64,
    t_ref_k: f64,
) -> Result<(f64, f64, f64), CoreOpsError> {
    let d = libm::fabs(delta_k);
    let t_inflect = ea_j_mol / (2.0 * R_GAS);
    if t0_k <= d + 1.0 || ea_j_mol <= 0.0 || t_ref_k <= 0.0 || (t0_k + d) >= t_inflect {
        return Err(CoreOpsError::InvalidConfig);
    }
    let (f_0, f_dd_0) = arrhenius_rate_and_second_deriv(t0_k, ea_j_mol, t_ref_k);
    let (f_p, f_dd_p) = arrhenius_rate_and_second_deriv(t0_k + d, ea_j_mol, t_ref_k);
    let (f_m, f_dd_m) = arrhenius_rate_and_second_deriv(t0_k - d, ea_j_mol, t_ref_k);
    let exact = 0.5 * (f_p + f_m) - f_0;

    // Sample interval endpoints & midpoint on [T_0 - d, T_0 + d] for exact convexity curvature extrema.
    // On T < T_peak of f''(T), f'' is strictly increasing, so min=f''(T_0-d), max=f''(T_0+d); check all 3 points cleanly.
    let f_dd_min = f_dd_m.min(f_dd_0).min(f_dd_p).max(0.0);
    let f_dd_max = f_dd_m.max(f_dd_0).max(f_dd_p).max(f_dd_min);
    // By Taylor/Peano representation: E(d) = 0.5 * d^2 * integral_{-1}^1 (1-|s|) f''(T_0 + s d) ds
    let lower = 0.5 * d * d * f_dd_min;
    let upper = 0.5 * d * d * f_dd_max;
    Ok((lower, exact, upper))
}

/// Paradox diagnostic comparing linear antipodal discrepancy vs nonlinear Arrhenius thermal excess.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZeroSumThermalReport {
    pub linear_antipodal_energy: f64,
    pub total_thermal_excess: f64,
    pub dual_lower_bound: f64,
    pub dual_upper_bound: f64,
    pub paradox_detected: bool,
}

/// Paper 97 Theorem 97.2: Evaluate paired perturbation traces `(left_delta, right_delta)` around `t0_k`.
/// Detects the convexity paradox whenever linear antipodal cancellation holds yet thermal damage excess is strictly positive.
pub fn audit_zerosum_thermal_paradox(
    t0_k: f64,
    ea_j_mol: f64,
    t_ref_k: f64,
    left_delta: &[f64],
    right_delta: &[f64],
) -> Result<ZeroSumThermalReport, CoreOpsError> {
    let n = left_delta.len().min(right_delta.len());
    if n == 0 {
        return Err(CoreOpsError::InvalidDimension);
    }
    let lin = zero_sum_antipodal_energy(&left_delta[..n], &right_delta[..n]);
    let (f_0, _) = arrhenius_rate_and_second_deriv(t0_k, ea_j_mol, t_ref_k);
    let mut sum_lb = 0.0_f64;
    let mut sum_ex = 0.0_f64;
    let mut sum_ub = 0.0_f64;
    for (&dl, &dr) in left_delta[..n].iter().zip(right_delta[..n].iter()) {
        let d_avg = 0.5 * (libm::fabs(dl) + libm::fabs(dr));
        let (fl, _) = arrhenius_rate_and_second_deriv(t0_k + dl, ea_j_mol, t_ref_k);
        let (fr, _) = arrhenius_rate_and_second_deriv(t0_k + dr, ea_j_mol, t_ref_k);
        sum_ex += 0.5 * (fl + fr) - f_0;
        if libm::fabs(dl + dr) < 1e-12 {
            let (lb, _, ub) = zerosum_convexity_dual_bounds(t0_k, d_avg, ea_j_mol, t_ref_k)?;
            sum_lb += lb;
            sum_ub += ub;
        }
    }
    let paradox_detected = lin <= 1e-12 && sum_ex > 1e-9;
    Ok(ZeroSumThermalReport {
        linear_antipodal_energy: lin,
        total_thermal_excess: sum_ex,
        dual_lower_bound: sum_lb,
        dual_upper_bound: sum_ub,
        paradox_detected,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_thm97_zerosum_convexity_dual_sandwich_and_paradox() {
        let t0 = 320.0;
        let t_ref = 300.0;
        let ea = 65_000.0;

        // 1) Thm 97.1: Strict convexity dual sandwich across oscillation amplitudes
        for delta in [2.0, 8.0, 18.0, 30.0] {
            let (lb, exact, ub) = zerosum_convexity_dual_bounds(t0, delta, ea, t_ref).unwrap();
            assert!(
                lb > 0.0 && lb <= exact + 1e-12 && exact <= ub + 1e-12,
                "Thm 97.1 sandwich violated at delta={delta}: lb={lb}, exact={exact}, ub={ub}"
            );
        }

        // 2) Thm 97.2: Exact antipodal pair (dl + dr == 0) has zero linear residual yet positive damage
        let left = [5.0, -10.0, 15.0, -20.0];
        let right = [-5.0, 10.0, -15.0, 20.0];
        let rep = audit_zerosum_thermal_paradox(t0, ea, t_ref, &left, &right).unwrap();
        assert_eq!(rep.linear_antipodal_energy, 0.0);
        assert!(rep.paradox_detected);
        assert!(rep.dual_lower_bound <= rep.total_thermal_excess + 1e-12);
        assert!(rep.total_thermal_excess <= rep.dual_upper_bound + 1e-12);
    }
}
