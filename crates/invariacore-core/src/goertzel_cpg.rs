use libm::{cos, exp, fabs, sin};

/// Zero-heap O(1) exponentially-windowed Goertzel resonator (drift-free at 1 kHz).
#[derive(Clone, Copy, Debug)]
struct ResonatorBin {
    r2: f64,
    two_r_cos: f64,
    s1: f64,
    s2: f64,
}

impl ResonatorBin {
    fn new(fs_hz: f64, target_hz: f64, window: usize) -> Self {
        let omega = 2.0 * core::f64::consts::PI * target_hz / fs_hz;
        let r = exp(-1.0 / (window.max(16) as f64));
        Self {
            r2: r * r,
            two_r_cos: 2.0 * r * cos(omega),
            s1: 0.0,
            s2: 0.0,
        }
    }

    #[inline]
    fn step(&mut self, x: f64) -> f64 {
        let s0 = x + self.two_r_cos * self.s1 - self.r2 * self.s2;
        self.s2 = self.s1;
        self.s1 = s0;
        let p =
            self.s1 * self.s1 + self.r2 * self.s2 * self.s2 - self.two_r_cos * self.s1 * self.s2;
        p.max(0.0)
    }
}

/// Pre-Warped Tustin Biquad Notch Filter (zeta_z = 0.015, zeta_p = 0.28).
#[derive(Clone, Copy, Debug)]
pub struct TustinNotch {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl TustinNotch {
    pub fn new(fs_hz: f64, f0_hz: f64, zeta_z: f64, zeta_p: f64) -> Self {
        let w0 = 2.0 * core::f64::consts::PI * f0_hz / fs_hz;
        let k = sin(w0) / (1.0 + cos(w0));
        let k2 = k * k;
        let norm = 1.0 / (1.0 + 2.0 * zeta_p * k + k2);
        Self {
            b0: (1.0 + 2.0 * zeta_z * k + k2) * norm,
            b1: 2.0 * (k2 - 1.0) * norm,
            b2: (1.0 - 2.0 * zeta_z * k + k2) * norm,
            a1: 2.0 * (k2 - 1.0) * norm,
            a2: (1.0 - 2.0 * zeta_p * k + k2) * norm,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        }
    }

    #[inline]
    pub fn filter(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CpgStepResult {
    pub spectral_ratio: f64,
    pub notched_signal: f64,
    pub damping_torque: f64,
    pub cyber_disconnect: bool,
    pub gate_multiplier: f64,
}

/// Layer 4 (P61): 1 kHz Resonance Cyber Governor (TR-CPG, zero-heap #![no_std]).
#[derive(Clone, Copy, Debug)]
pub struct GoertzelCpg {
    target: ResonatorBin,
    low_sb: ResonatorBin,
    high_sb: ResonatorBin,
    notch: TustinNotch,
    pub tau_spec: f64,
    pub rocof_tol_hz_s: f64,
    pub k_d: f64,
}

impl GoertzelCpg {
    pub fn new(fs_hz: f64, target_hz: f64, window: usize) -> Self {
        Self {
            target: ResonatorBin::new(fs_hz, target_hz, window),
            low_sb: ResonatorBin::new(fs_hz, 0.40 * target_hz, window),
            high_sb: ResonatorBin::new(fs_hz, 1.75 * target_hz, window),
            notch: TustinNotch::new(fs_hz, target_hz, 0.015, 0.28),
            tau_spec: 12.0,
            rocof_tol_hz_s: 0.01,
            k_d: 8.5,
        }
    }

    #[inline]
    pub fn step(&mut self, local_rocof: f64, fleet_median_rocof: f64) -> CpgStepResult {
        let diff = local_rocof - fleet_median_rocof;
        let pt = self.target.step(diff);
        let pl = self.low_sb.step(diff);
        let ph = self.high_sb.step(diff);
        let ratio = pt / (0.5 * (pl + ph) + 1e-12);

        let notched = self.notch.filter(local_rocof);
        let is_atk = ratio > self.tau_spec && fabs(diff) > self.rocof_tol_hz_s;
        let gate = if is_atk { 0.0 } else { 1.0 };

        CpgStepResult {
            spectral_ratio: ratio,
            notched_signal: notched * gate,
            damping_torque: -self.k_d * notched * gate,
            cyber_disconnect: is_atk,
            gate_multiplier: gate,
        }
    }
}
