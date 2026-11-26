use alloc::vec::Vec;
use libm::sin;

pub struct RedTeamInjector;

impl RedTeamInjector {
    pub fn inject_fdia_step(series: &[f64], start_idx: usize, bias: f64) -> Vec<f64> {
        series
            .iter()
            .enumerate()
            .map(|(i, &v)| if i >= start_idx { v + bias } else { v })
            .collect()
    }

    pub fn inject_apt_drift(series: &[f64], start_idx: usize, slope: f64) -> Vec<f64> {
        series
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                if i >= start_idx {
                    v + slope * ((i - start_idx) as f64)
                } else {
                    v
                }
            })
            .collect()
    }

    pub fn inject_resonance(
        series: &[f64],
        start_idx: usize,
        fs_hz: f64,
        target_hz: f64,
        amp: f64,
    ) -> Vec<f64> {
        let w = 2.0 * core::f64::consts::PI * target_hz / fs_hz;
        series
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                if i >= start_idx {
                    v + amp * sin(w * ((i - start_idx) as f64))
                } else {
                    v
                }
            })
            .collect()
    }
}
