use libm::fabs;

#[derive(Clone, Copy, Debug)]
pub struct FdiaInput {
    pub temp_meas_c: f64,
    pub temp_amb_c: f64,
    pub p_loss_kw: f64,
    pub v_meas_ms: f64,
    pub v_wake_ref_ms: f64,
    pub dt_sec: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct FdiaStepResult {
    pub r_thermal_kw: f64,
    pub r_spatial_ms: f64,
    pub virtual_temp_c: f64,
    pub is_fdia_alert: bool,
}

/// Layer 1 (P26): First-Law Thermal Residual + Wake Consensus + Switching Luenberger.
#[derive(Clone, Debug)]
pub struct FdiaObserver {
    pub temp_est_c: f64,
    pub c_th: f64,
    pub h_loss: f64,
    pub l_gain: f64,
    pub r_th_limit: f64,
    pub r_sp_limit: f64,
}

impl FdiaObserver {
    pub fn new(init_temp_c: f64) -> Self {
        Self {
            temp_est_c: init_temp_c,
            c_th: 120.0,
            h_loss: 0.45,
            l_gain: 0.35,
            r_th_limit: 8.5,
            r_sp_limit: 1.5,
        }
    }

    pub fn step(&mut self, inp: FdiaInput) -> FdiaStepResult {
        let r_spatial = fabs(inp.v_meas_ms - inp.v_wake_ref_ms);
        let q_est = self.h_loss * (self.temp_est_c - inp.temp_amb_c);
        let q_meas = self.h_loss * (inp.temp_meas_c - inp.temp_amb_c);
        let r_thermal = fabs(q_meas - q_est);
        let is_alert = r_thermal > self.r_th_limit || r_spatial > self.r_sp_limit;

        let innov = if is_alert {
            0.0
        } else {
            inp.temp_meas_c - self.temp_est_c
        };
        let d_temp = ((inp.p_loss_kw - q_est) / self.c_th) + self.l_gain * innov;
        self.temp_est_c += d_temp * inp.dt_sec;

        FdiaStepResult {
            r_thermal_kw: r_thermal,
            r_spatial_ms: r_spatial,
            virtual_temp_c: self.temp_est_c,
            is_fdia_alert: is_alert,
        }
    }
}
