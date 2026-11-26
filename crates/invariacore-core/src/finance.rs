use libm::fabs;

#[derive(Clone, Copy, Debug)]
pub struct MuleStepReport {
    pub balance_delta: f64,
    pub pass_through_ratio: f64,
    pub cumulative_velocity: f64,
    pub is_mule_alert: bool,
}

/// Domain Pack 2 (Finance): Zero-Capacitance Pass-Through + Cumulative Velocity Witness.
#[derive(Clone, Copy, Debug)]
pub struct ZeroCapacitanceGuard {
    pub cumulative_velocity: f64,
    pub decay: f64,
    pub pass_through_limit: f64,
    pub velocity_limit: f64,
}

impl ZeroCapacitanceGuard {
    pub fn new(pass_through_limit: f64, velocity_limit: f64) -> Self {
        Self {
            cumulative_velocity: 0.0,
            decay: 0.99,
            pass_through_limit,
            velocity_limit,
        }
    }

    pub fn step(&mut self, inflow: f64, outflow: f64, fee: f64, kyc_income: f64) -> MuleStepReport {
        let delta = inflow - outflow - fee;
        let max_flow = inflow.max(outflow).max(1e-9);
        let min_flow = inflow.min(outflow).max(0.0);
        let pass_through = min_flow / max_flow;

        let excess_vel = (inflow / kyc_income.max(1.0) - 1.0).max(0.0);
        self.cumulative_velocity = self.decay * self.cumulative_velocity + excess_vel;

        let zero_cap = fabs(delta) <= 0.05 * max_flow && pass_through >= self.pass_through_limit;
        let is_alert =
            (zero_cap && inflow > kyc_income) || self.cumulative_velocity > self.velocity_limit;

        MuleStepReport {
            balance_delta: delta,
            pass_through_ratio: pass_through,
            cumulative_velocity: self.cumulative_velocity,
            is_mule_alert: is_alert,
        }
    }
}

/// Macro orthogonal witness (M*V = P*Y): compares cash surge vs real-economy indicators.
pub fn macro_cash_witness(cash_ratio: f64, vat_ratio: f64, elec_ratio: f64, pos_ratio: f64) -> f64 {
    let real_econ = (vat_ratio + elec_ratio + pos_ratio) / 3.0;
    (cash_ratio - real_econ).max(0.0)
}
