#![allow(clippy::needless_range_loop)]
//! Paper 88: Antipodal Zero-Sum Conservation & Dual-Ring TOF Coincidence Gate (#![no_std], Zero-Heap).

/// Zero-sum antipodal conservation energy `sum_i (left[i] + right[i])^2`.
/// Attains the exact zero floor `0.0` iff channels satisfy exact antipodal symmetry `right == -left`.
#[inline]
pub fn zero_sum_antipodal_energy(left: &[f64], right: &[f64]) -> f64 {
    let n = left.len().min(right.len());
    let mut energy = 0.0_f64;
    for i in 0..n {
        let s = left[i] + right[i];
        energy += s * s;
    }
    energy
}

/// Fixed-capacity dual ring buffer for antipodal coincidence gating & TOF localization (`#![no_std]`, Zero-Heap).
#[derive(Clone, Debug)]
pub struct CoincidenceGate<const W: usize> {
    ring_left: [f64; W],
    ring_right: [f64; W],
    head: usize,
    filled: usize,
}

impl<const W: usize> Default for CoincidenceGate<W> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const W: usize> CoincidenceGate<W> {
    pub const fn new() -> Self {
        Self {
            ring_left: [0.0; W],
            ring_right: [0.0; W],
            head: 0,
            filled: 0,
        }
    }

    /// Push paired sensor measurements `(left, right)` into fixed dual ring buffers in `O(1)`.
    pub fn push_pair(&mut self, left_val: f64, right_val: f64) {
        if W == 0 {
            return;
        }
        self.ring_left[self.head] = if left_val.is_finite() { left_val } else { 0.0 };
        self.ring_right[self.head] = if right_val.is_finite() {
            right_val
        } else {
            0.0
        };
        self.head = (self.head + 1) % W;
        if self.filled < W {
            self.filled += 1;
        }
    }

    /// Current zero-sum conservation residual across active dual-ring window.
    pub fn window_zero_sum_energy(&self) -> f64 {
        zero_sum_antipodal_energy(
            &self.ring_left[..self.filled],
            &self.ring_right[..self.filled],
        )
    }

    /// Time-of-Flight (TOF) spatial fault localization `dx = 0.5 * speed * (t_a - t_b)`.
    #[inline]
    pub fn localize_tof(t_a: f64, t_b: f64, speed: f64) -> f64 {
        0.5 * speed * (t_a - t_b)
    }

    /// Poisson accidental coincidence background rate upper bound `2 * tau_window * rate_a * rate_b`.
    #[inline]
    pub fn poisson_acc_rate_bound(rate_a: f64, rate_b: f64, tau_window: f64) -> f64 {
        2.0 * tau_window.max(0.0) * rate_a.max(0.0) * rate_b.max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn antipodal_zero_sum_floor_and_tof_coincidence() {
        let mut gate = CoincidenceGate::<16>::new();
        for i in 0..20 {
            let v = libm::sin(0.3 * (i as f64));
            gate.push_pair(v, -v);
        }
        // Exact zero-sum floor when antipodal symmetry holds
        assert!(gate.window_zero_sum_energy() <= 1e-24);
        assert_eq!(zero_sum_antipodal_energy(&[1.5, -2.0], &[-1.5, 2.0]), 0.0);

        // Single-channel spoofing immediately breaks zero-sum floor
        gate.push_pair(1.0, 0.2);
        assert!(gate.window_zero_sum_energy() > 1.4);

        let dx = CoincidenceGate::<16>::localize_tof(12.0, 8.0, 0.2);
        assert!((dx - 0.4).abs() < 1e-12);
        let acc = CoincidenceGate::<16>::poisson_acc_rate_bound(100.0, 50.0, 1e-6);
        assert!((acc - 0.01).abs() < 1e-12);
    }
}
