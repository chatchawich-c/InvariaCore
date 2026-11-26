use libm::log;

#[derive(Clone, Copy, Debug)]
pub struct AuditStepReport {
    pub capacity_violation: f64,
    pub cumulative_padding: f64,
    pub is_padding_alert: bool,
}

/// Domain Pack 3 (Audit): Per-ID Capacity & Irreversible Cumulative ID-Padding Witness.
#[derive(Clone, Copy, Debug)]
pub struct IdRecyclingGuard {
    pub cumulative_padding: f64,
    pub decay: f64,
    pub padding_limit: f64,
}

impl IdRecyclingGuard {
    pub fn new(padding_limit: f64) -> Self {
        Self {
            cumulative_padding: 0.0,
            decay: 0.99,
            padding_limit,
        }
    }

    pub fn step(&mut self, id_events: f64, physical_capacity: f64) -> AuditStepReport {
        let viol = (id_events - physical_capacity).max(0.0);
        self.cumulative_padding = self.decay * self.cumulative_padding + viol;
        let is_alert = viol > 0.0 || self.cumulative_padding > self.padding_limit;
        AuditStepReport {
            capacity_violation: viol,
            cumulative_padding: self.cumulative_padding,
            is_padding_alert: is_alert,
        }
    }
}

/// Orthogonal witness: Shannon entropy of unique IDs (drops sharply under ID recycling).
pub fn unique_id_entropy(id_counts: &[usize]) -> f64 {
    let total: usize = id_counts.iter().sum();
    if total == 0 {
        return 0.0;
    }
    let tot_f = total as f64;
    let mut h = 0.0;
    for &c in id_counts {
        if c > 0 {
            let p = (c as f64) / tot_f;
            h -= p * log(p);
        }
    }
    h
}
