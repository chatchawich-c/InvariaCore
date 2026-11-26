use alloc::vec::Vec;
use libm::{atan2, cos, pow, sin};

pub struct YawInvariantOut {
    pub delta_rad: Vec<f64>,
    pub sin_delta: Vec<f64>,
    pub cos_delta: Vec<f64>,
    pub yaw_factor: Vec<f64>,
}

/// Cyclic SO(2) yaw-misalignment invariance (discontinuity-free at 0/360 deg).
pub fn yaw_invariant(wind_deg: &[f64], nacelle_deg: &[f64], p_exp: f64) -> YawInvariantOut {
    let n = wind_deg.len().min(nacelle_deg.len());
    let deg2rad = core::f64::consts::PI / 180.0;
    let mut delta_rad = Vec::with_capacity(n);
    let mut sin_delta = Vec::with_capacity(n);
    let mut cos_delta = Vec::with_capacity(n);
    let mut yaw_factor = Vec::with_capacity(n);

    for (&w, &nac) in wind_deg.iter().zip(nacelle_deg.iter()) {
        let diff = (w - nac) * deg2rad;
        let s = sin(diff);
        let c = cos(diff);
        delta_rad.push(atan2(s, c));
        sin_delta.push(s);
        cos_delta.push(c);
        yaw_factor.push(pow(c.max(0.0), p_exp));
    }
    YawInvariantOut {
        delta_rad,
        sin_delta,
        cos_delta,
        yaw_factor,
    }
}
