use alloc::vec;
use alloc::vec::Vec;
use libm::exp;

/// Layer 6: Mixed-Strategy Nash / MWU Guard countering Goodhart's Law.
#[derive(Clone, Debug)]
pub struct NashGameGuard {
    pub probs: Vec<f64>,
    pub eta: f64,
    pub min_prob: f64,
}

impl NashGameGuard {
    pub fn new(num_strategies: usize, eta: f64) -> Self {
        assert!(num_strategies > 0);
        let init_p = 1.0 / (num_strategies as f64);
        Self {
            probs: vec![init_p; num_strategies],
            eta,
            min_prob: 0.02 / (num_strategies as f64),
        }
    }

    pub fn update(&mut self, losses: &[f64]) -> &[f64] {
        assert_eq!(losses.len(), self.probs.len());
        let mut sum = 0.0;
        for (p, &loss) in self.probs.iter_mut().zip(losses.iter()) {
            *p *= exp(-self.eta * loss.clamp(0.0, 1.0));
            sum += *p;
        }
        if sum > 0.0 {
            let mut norm = 0.0;
            for p in &mut self.probs {
                *p = (*p / sum).max(self.min_prob);
                norm += *p;
            }
            for p in &mut self.probs {
                *p /= norm;
            }
        }
        &self.probs
    }

    pub fn select_strategy(&self, u_uniform: f64) -> usize {
        let u = u_uniform.clamp(0.0, 0.999_999_999);
        let mut cdf = 0.0;
        for (idx, &p) in self.probs.iter().enumerate() {
            cdf += p;
            if u <= cdf {
                return idx;
            }
        }
        self.probs.len() - 1
    }

    #[inline]
    pub fn strategic_priority(&self, strategy_idx: usize, invaria_score: f64) -> f64 {
        self.probs[strategy_idx] * invaria_score
    }
}
