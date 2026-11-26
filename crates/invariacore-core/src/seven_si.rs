use alloc::vec;
use alloc::vec::Vec;
use libm::{fabs, sqrt};

#[derive(Clone, Debug)]
pub struct SevenSiReport {
    pub residual_norm: f64,
    pub max_drift: f64,
    pub compromised_sensors: Vec<usize>,
}

/// Layer 3 (P54): 7-SI Conservation Engine & Irreversible Cumulative Witness.
#[derive(Clone, Debug)]
pub struct SevenSiEngine {
    pub a_matrix: Vec<f64>,
    pub m_invariants: usize,
    pub n_sensors: usize,
    pub cumulative_drift: Vec<f64>,
    pub drift_decay: f64,
}

impl SevenSiEngine {
    pub fn new(a_matrix: Vec<f64>, m_invariants: usize, n_sensors: usize) -> Self {
        assert_eq!(a_matrix.len(), m_invariants * n_sensors);
        Self {
            a_matrix,
            m_invariants,
            n_sensors,
            cumulative_drift: vec![0.0; m_invariants],
            drift_decay: 0.995,
        }
    }

    pub fn evaluate(&mut self, x: &[f64], sensor_threshold: f64) -> SevenSiReport {
        assert_eq!(x.len(), self.n_sensors);
        let mut r = vec![0.0; self.m_invariants];
        let mut sq_sum = 0.0;

        for ((row, ri), drift) in self
            .a_matrix
            .chunks_exact(self.n_sensors)
            .zip(r.iter_mut())
            .zip(self.cumulative_drift.iter_mut())
        {
            let acc: f64 = row.iter().zip(x.iter()).map(|(&a, &xj)| a * xj).sum();
            *ri = acc;
            sq_sum += acc * acc;
            *drift = self.drift_decay * (*drift) + fabs(acc);
        }

        let mut blame = vec![0.0; self.n_sensors];
        for (row, &ri) in self.a_matrix.chunks_exact(self.n_sensors).zip(r.iter()) {
            for (b, &aij) in blame.iter_mut().zip(row.iter()) {
                *b += fabs(aij * ri);
            }
        }

        let compromised_sensors = blame
            .iter()
            .enumerate()
            .filter_map(|(j, &b)| if b > sensor_threshold { Some(j) } else { None })
            .collect();

        let max_drift = self
            .cumulative_drift
            .iter()
            .copied()
            .fold(0.0_f64, f64::max);

        SevenSiReport {
            residual_norm: sqrt(sq_sum),
            max_drift,
            compromised_sensors,
        }
    }

    pub fn effective_rank(&self, eps: f64) -> usize {
        self.a_matrix
            .chunks_exact(self.n_sensors)
            .filter(|row| row.iter().map(|&v| v * v).sum::<f64>() > eps)
            .count()
    }
}
