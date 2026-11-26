use alloc::vec::Vec;
use libm::exp;

pub const R_GAS: f64 = 8.314_462_6;

/// Arrhenius Cumulative Thermal Dose (CTD): returns (series, total).
pub fn arrhenius_ctd(temps_k: &[f64], dt_sec: f64, ea_j_mol: f64, t_ref_k: f64) -> (Vec<f64>, f64) {
    let mut series = Vec::with_capacity(temps_k.len());
    let mut acc = 0.0;
    let inv_ref = 1.0 / t_ref_k;
    for &t in temps_k {
        let rate = exp(-(ea_j_mol / R_GAS) * ((1.0 / t.max(1.0)) - inv_ref));
        acc += rate * dt_sec;
        series.push(acc);
    }
    (series, acc)
}
