pub const BETZ_LIMIT: f64 = 16.0 / 27.0;

/// Betz-bound physics residual: returns (mean_squared_violation, violation_fraction).
pub fn betz_residual(v_ms: &[f64], rho: &[f64], area_m2: f64, p_pred_w: &[f64]) -> (f64, f64) {
    let mut sq_sum = 0.0;
    let mut viol_cnt = 0usize;
    let mut n = 0usize;

    for ((&v, &r), &p_pred) in v_ms.iter().zip(rho.iter()).zip(p_pred_w.iter()) {
        n += 1;
        let p_betz = BETZ_LIMIT * 0.5 * r * area_m2 * v * v * v;
        let excess = (p_pred - p_betz).max(0.0);
        if excess > 0.0 {
            viol_cnt += 1;
            sq_sum += excess * excess;
        }
    }
    if n == 0 {
        return (0.0, 0.0);
    }
    (sq_sum / (n as f64), (viol_cnt as f64) / (n as f64))
}
