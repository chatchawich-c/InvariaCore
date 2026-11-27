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

/// Tripartite Sheaf Auditor `(recorder_val, id_val, budget_val)` detecting topological
/// obstruction $H^1 \ne 0$ across `(recorder)-(id)-(budget)` claims.
#[inline]
pub fn tripartite_sheaf_obstruction(
    recorder_claims: &[f64],
    id_claims: &[f64],
    budget_claims: &[f64],
) -> f64 {
    let n = recorder_claims
        .len()
        .min(id_claims.len())
        .min(budget_claims.len());
    if n == 0 {
        return 0.0;
    }
    let mut energy = 0.0;
    for i in 0..n {
        let d1 = recorder_claims[i] - id_claims[i];
        let d2 = id_claims[i] - budget_claims[i];
        let d3 = budget_claims[i] - recorder_claims[i];
        energy += d1 * d1 + d2 * d2 + d3 * d3;
    }
    energy / (n as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tripartite_sheaf_obstruction() {
        let consistent =
            tripartite_sheaf_obstruction(&[100.0, 50.0], &[100.0, 50.0], &[100.0, 50.0]);
        let inconsistent =
            tripartite_sheaf_obstruction(&[100.0, 50.0], &[10.0, 50.0], &[100.0, 50.0]);
        assert!(consistent < 1e-12);
        assert!(inconsistent > 100.0);
    }
}
