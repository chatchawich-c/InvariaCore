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

/// Two-Player Zero-Sum / Stackelberg Inspection Solver computing defender mixed strategy `p*`
/// over rows of payoff matrix `A` (defender x adversary) via MWU so `E[Payoff_adv] <= 0`.
pub struct ZeroSumNashSolver;

impl ZeroSumNashSolver {
    /// Solve for defender mixed strategy `p*` given `payoff_matrix[i][j]` (adversary payoff when
    /// defender plays `i` and adversary plays `j`). Returns `(p_star, max_adv_expected_payoff)`.
    pub fn solve_minimax(payoff_matrix: &[&[f64]], iters: usize, eta: f64) -> (Vec<f64>, f64) {
        let m = payoff_matrix.len();
        assert!(m > 0);
        let n = payoff_matrix[0].len();
        assert!(n > 0);
        let mut p = vec![1.0 / (m as f64); m];
        let mut q = vec![1.0 / (n as f64); n];
        for _ in 0..iters {
            // Adversary best-response / MWU ascent on q
            let mut q_sum = 0.0;
            for (j, qj) in q.iter_mut().enumerate() {
                let mut g_j = 0.0;
                for (i, pi) in p.iter().enumerate() {
                    g_j += pi * payoff_matrix[i][j];
                }
                *qj *= exp(eta * g_j.clamp(-5.0, 5.0));
                q_sum += *qj;
            }
            if q_sum > 0.0 {
                for qj in &mut q {
                    *qj /= q_sum;
                }
            }
            // Defender MWU descent on p
            let mut p_sum = 0.0;
            for (i, pi) in p.iter_mut().enumerate() {
                let mut l_i = 0.0;
                for (j, &qj) in q.iter().enumerate() {
                    l_i += qj * payoff_matrix[i][j];
                }
                *pi *= exp(-eta * l_i.clamp(-5.0, 5.0));
                p_sum += *pi;
            }
            if p_sum > 0.0 {
                for pi in &mut p {
                    *pi /= p_sum;
                }
            }
        }
        let mut exp_payoffs = vec![0.0; n];
        for (i, &pi) in p.iter().enumerate() {
            for (j, &val) in payoff_matrix[i].iter().take(n).enumerate() {
                exp_payoffs[j] += pi * val;
            }
        }
        let max_adv = exp_payoffs.into_iter().fold(f64::NEG_INFINITY, f64::max);
        (p, max_adv)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero_sum_nash_solver_suppresses_fraud_payoff() {
        // Matching-pennies-like inspection game shifted so defender can force payoff <= 0
        let r0 = [-1.0, 0.5];
        let r1 = [0.5, -1.0];
        let (p_star, max_adv) = ZeroSumNashSolver::solve_minimax(&[&r0, &r1], 200, 0.1);
        assert_eq!(p_star.len(), 2);
        assert!(max_adv <= 0.0);
    }
}
