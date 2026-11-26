use alloc::vec::Vec;
use libm::ceil;

#[derive(Clone, Copy, Debug)]
pub struct AciDecision {
    pub is_alert: bool,
    pub threshold: f64,
    pub alpha_t: f64,
    pub confidence: f64,
}

/// Layer 5 (P64): Online Adaptive Conformal Inference (Distribution-Free FAR).
#[derive(Clone, Debug)]
pub struct ConformalAci {
    pub target_alpha: f64,
    pub alpha_t: f64,
    pub gamma: f64,
    calibration_scores: Vec<f64>,
}

impl ConformalAci {
    pub fn new(target_alpha: f64, gamma: f64) -> Self {
        Self {
            target_alpha,
            alpha_t: target_alpha,
            gamma,
            calibration_scores: Vec::new(),
        }
    }

    pub fn fit_calibration(&mut self, mut scores: Vec<f64>) {
        scores.sort_by(f64::total_cmp);
        self.calibration_scores = scores;
        self.alpha_t = self.target_alpha;
    }

    pub fn current_threshold(&self) -> f64 {
        if self.calibration_scores.is_empty() {
            return f64::INFINITY;
        }
        let q = (1.0 - self.alpha_t).clamp(0.0, 1.0);
        let idx = (ceil(q * (self.calibration_scores.len() as f64)) as usize)
            .saturating_sub(1)
            .min(self.calibration_scores.len() - 1);
        self.calibration_scores[idx]
    }

    pub fn update(&mut self, score: f64) -> AciDecision {
        let threshold = self.current_threshold();
        let is_alert = score > threshold;
        let err_t = if is_alert { 1.0 } else { 0.0 };
        self.alpha_t = (self.alpha_t + self.gamma * (self.target_alpha - err_t)).clamp(1e-4, 0.5);

        AciDecision {
            is_alert,
            threshold,
            alpha_t: self.alpha_t,
            confidence: (1.0 - self.alpha_t).clamp(0.0, 1.0),
        }
    }
}
