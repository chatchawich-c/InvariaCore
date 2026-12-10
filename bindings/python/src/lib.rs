#![allow(clippy::useless_conversion)]
use invariacore_core::{
    aero, audit, conformal_aci, drift_filter, fdia_observer, finance, game_guard, goertzel_cpg,
    monotonic, redteam, seven_si, sheaf_auditor, symmetry, thermal,
};
use pyo3::prelude::*;
use pyo3::types::PyDict;

#[pyfunction]
fn diffuse_common_mode(
    py: Python<'_>,
    x: Vec<f64>,
    edges: Vec<(usize, usize, f64)>,
    tau: f64,
    steps: usize,
) -> (Vec<f64>, Vec<f64>, f64) {
    py.allow_threads(|| {
        let ge: Vec<drift_filter::GraphEdge> = edges
            .into_iter()
            .map(|(u, v, weight)| drift_filter::GraphEdge { u, v, weight })
            .collect();
        let r = drift_filter::diffuse_common_mode(&x, &ge, tau, steps);
        (r.common_mode, r.local_residual, r.max_common_shift)
    })
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn fdia_step<'py>(
    py: Python<'py>,
    init_temp_c: f64,
    temp_meas_c: f64,
    temp_amb_c: f64,
    p_loss_kw: f64,
    v_meas_ms: f64,
    v_wake_ref_ms: f64,
    dt_sec: f64,
) -> PyResult<Bound<'py, PyDict>> {
    let mut obs = fdia_observer::FdiaObserver::new(init_temp_c);
    let r = obs.step(fdia_observer::FdiaInput {
        temp_meas_c,
        temp_amb_c,
        p_loss_kw,
        v_meas_ms,
        v_wake_ref_ms,
        dt_sec,
    });
    let d = PyDict::new_bound(py);
    d.set_item("r_thermal_kw", r.r_thermal_kw)?;
    d.set_item("r_spatial_ms", r.r_spatial_ms)?;
    d.set_item("virtual_temp_c", r.virtual_temp_c)?;
    d.set_item("is_fdia_alert", r.is_fdia_alert)?;
    Ok(d)
}

#[pyfunction]
fn sheaf_energy(
    py: Python<'_>,
    n_nodes: usize,
    edges: Vec<(usize, usize, f64, f64)>,
    node_values: Vec<f64>,
    node_threshold: f64,
) -> (f64, f64, Vec<usize>) {
    py.allow_threads(|| {
        let se: Vec<sheaf_auditor::SheafEdge> = edges
            .into_iter()
            .map(|(u, v, f_u, f_v)| sheaf_auditor::SheafEdge { u, v, f_u, f_v })
            .collect();
        let aud = sheaf_auditor::SheafAuditor::new(n_nodes, se);
        let r = aud.audit(&node_values, node_threshold);
        (r.dirichlet_energy, r.common_mode_shift, r.obstructed_nodes)
    })
}

#[pyfunction]
fn check_seven_si(
    py: Python<'_>,
    a_matrix: Vec<f64>,
    m_invariants: usize,
    n_sensors: usize,
    samples: Vec<Vec<f64>>,
    sensor_threshold: f64,
) -> Vec<(f64, f64, Vec<usize>)> {
    py.allow_threads(|| {
        let mut eng = seven_si::SevenSiEngine::new(a_matrix, m_invariants, n_sensors);
        samples
            .iter()
            .map(|row| {
                let r = eng.evaluate(row, sensor_threshold);
                (r.residual_norm, r.max_drift, r.compromised_sensors)
            })
            .collect()
    })
}

#[pyfunction]
fn cpg_step(
    py: Python<'_>,
    samples: Vec<f64>,
    fleet_rocof: Vec<f64>,
    fs_hz: f64,
    target_hz: f64,
    window: usize,
) -> Vec<(f64, f64, f64, bool)> {
    py.allow_threads(|| {
        let mut cpg = goertzel_cpg::GoertzelCpg::new(fs_hz, target_hz, window);
        samples
            .into_iter()
            .zip(fleet_rocof)
            .map(|(x, f)| {
                let r = cpg.step(x, f);
                (
                    r.spectral_ratio,
                    r.notched_signal,
                    r.damping_torque,
                    r.cyber_disconnect,
                )
            })
            .collect()
    })
}

#[pyfunction]
fn aci_update(target_alpha: f64, gamma: f64, cal_scores: Vec<f64>, score: f64) -> (bool, f64, f64) {
    let mut aci = conformal_aci::ConformalAci::new(target_alpha, gamma);
    aci.fit_calibration(cal_scores);
    let d = aci.update(score);
    (d.is_alert, d.threshold, d.confidence)
}

#[pyfunction]
fn nash_update(num_strategies: usize, eta: f64, losses: Vec<f64>) -> Vec<f64> {
    let mut g = game_guard::NashGameGuard::new(num_strategies, eta);
    g.update(&losses).to_vec()
}

#[pyfunction]
fn inject_fdia_step(series: Vec<f64>, start_idx: usize, bias: f64) -> Vec<f64> {
    redteam::RedTeamInjector::inject_fdia_step(&series, start_idx, bias)
}

#[pyfunction]
fn inject_apt_drift(series: Vec<f64>, start_idx: usize, slope: f64) -> Vec<f64> {
    redteam::RedTeamInjector::inject_apt_drift(&series, start_idx, slope)
}

#[pyfunction]
fn inject_resonance(
    series: Vec<f64>,
    start_idx: usize,
    fs_hz: f64,
    target_hz: f64,
    amp: f64,
) -> Vec<f64> {
    redteam::RedTeamInjector::inject_resonance(&series, start_idx, fs_hz, target_hz, amp)
}

#[pyfunction]
fn arrhenius_ctd(
    py: Python<'_>,
    temps_k: Vec<f64>,
    dt_sec: f64,
    ea: f64,
    t_ref: f64,
) -> (Vec<f64>, f64) {
    py.allow_threads(|| thermal::arrhenius_ctd(&temps_k, dt_sec, ea, t_ref))
}

#[pyfunction]
fn betz_residual(
    py: Python<'_>,
    v: Vec<f64>,
    rho: Vec<f64>,
    area: f64,
    p_pred: Vec<f64>,
) -> (f64, f64) {
    py.allow_threads(|| aero::betz_residual(&v, &rho, area, &p_pred))
}

#[pyfunction]
#[pyo3(signature = (wind_deg, nacelle_deg, p=3.0))]
fn yaw_invariant(
    py: Python<'_>,
    wind_deg: Vec<f64>,
    nacelle_deg: Vec<f64>,
    p: f64,
) -> (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) {
    let o = py.allow_threads(|| symmetry::yaw_invariant(&wind_deg, &nacelle_deg, p));
    (o.delta_rad, o.sin_delta, o.cos_delta, o.yaw_factor)
}

#[pyfunction]
fn project_health_monotonic(py: Python<'_>, scores: Vec<f64>) -> Vec<f64> {
    py.allow_threads(|| monotonic::pava_nonincreasing(&scores))
}

#[pyfunction]
fn mule_guard_step(
    inflow: f64,
    outflow: f64,
    fee: f64,
    kyc_income: f64,
    pt_lim: f64,
    vel_lim: f64,
) -> (f64, f64, f64, bool) {
    let mut g = finance::ZeroCapacitanceGuard::new(pt_lim, vel_lim);
    let r = g.step(inflow, outflow, fee, kyc_income);
    (
        r.balance_delta,
        r.pass_through_ratio,
        r.cumulative_velocity,
        r.is_mule_alert,
    )
}

#[pyfunction]
fn macro_cash_witness(cash_ratio: f64, vat_ratio: f64, elec_ratio: f64, pos_ratio: f64) -> f64 {
    finance::macro_cash_witness(cash_ratio, vat_ratio, elec_ratio, pos_ratio)
}

#[pyfunction]
fn id_recycling_step(
    id_events: f64,
    physical_capacity: f64,
    padding_limit: f64,
) -> (f64, f64, bool) {
    let mut g = audit::IdRecyclingGuard::new(padding_limit);
    let r = g.step(id_events, physical_capacity);
    (
        r.capacity_violation,
        r.cumulative_padding,
        r.is_padding_alert,
    )
}

#[pyfunction]
fn unique_id_entropy(id_counts: Vec<usize>) -> f64 {
    audit::unique_id_entropy(&id_counts)
}

#[pyfunction]
#[pyo3(signature = (payoff_matrix, iters=200, eta=0.1))]
fn solve_minimax_nash(payoff_matrix: Vec<Vec<f64>>, iters: usize, eta: f64) -> (Vec<f64>, f64) {
    let refs: Vec<&[f64]> = payoff_matrix.iter().map(|r| r.as_slice()).collect();
    game_guard::ZeroSumNashSolver::solve_minimax(&refs, iters, eta)
}

#[pyfunction]
fn decouple_macro_seasonality(regional_signals: Vec<f64>, edges: Vec<(usize, usize)>) -> Vec<f64> {
    let mut out = vec![0.0; regional_signals.len()];
    finance::decouple_macro_seasonality(&regional_signals, &edges, &mut out);
    out
}

#[pyfunction]
fn tripartite_sheaf_obstruction(
    recorder_claims: Vec<f64>,
    id_claims: Vec<f64>,
    budget_claims: Vec<f64>,
) -> f64 {
    audit::tripartite_sheaf_obstruction(&recorder_claims, &id_claims, &budget_claims)
}

#[pyfunction]
#[pyo3(signature = (sigma_min=0.15, balance_delta=0.0, nash_payoff=-0.05))]
fn emit_smt2(sigma_min: f64, balance_delta: f64, nash_payoff: f64) -> String {
    use invariacore_core::cert::{CertificateEmitter, InvariaCertificate};
    InvariaCertificate {
        sigma_min,
        balance_delta,
        nash_payoff,
    }
    .emit_smt2()
}

#[pyfunction]
#[pyo3(signature = (sigma_min=0.15, balance_delta=0.0, nash_payoff=-0.05))]
fn emit_lean4(sigma_min: f64, balance_delta: f64, nash_payoff: f64) -> String {
    use invariacore_core::cert::{CertificateEmitter, InvariaCertificate};
    InvariaCertificate {
        sigma_min,
        balance_delta,
        nash_payoff,
    }
    .emit_lean4()
}

#[pyclass]
#[derive(Clone)]
struct RankEProcess {
    inner: invariacore_core::RankEProcess,
    last_triggered: bool,
}

#[pymethods]
impl RankEProcess {
    #[new]
    #[pyo3(signature = (m=16, alpha=0.05, omega=0.5, kappa=0.5, gamma=0.5))]
    fn new(m: usize, alpha: f64, omega: f64, kappa: f64, gamma: f64) -> Self {
        Self {
            inner: invariacore_core::RankEProcess::new(m, alpha, omega, kappa, gamma),
            last_triggered: false,
        }
    }

    fn update(&mut self, x: Vec<f64>, y: Vec<f64>) -> (bool, f64, f64) {
        let (trig, w, e) = self.inner.update_block(&x, &y);
        self.last_triggered = trig;
        (trig, w, e)
    }

    #[getter]
    fn martingale_value(&self) -> f64 {
        self.inner.wealth
    }

    #[getter]
    fn triggered(&self) -> bool {
        self.last_triggered
    }
}

#[pyfunction]
fn sheaf_schrodinger_localize(
    py: Python<'_>,
    n_nodes: usize,
    edges: Vec<(usize, usize, f64)>,
    v_pot: Vec<f64>,
) -> (f64, Vec<f64>) {
    py.allow_threads(|| {
        invariacore_core::sheaf_schrodinger::sheaf_schrodinger_localize(n_nodes, &edges, &v_pot)
    })
}

#[pyfunction]
fn fit_theil_sen_edge(py: Python<'_>, x_u: Vec<f64>, x_v: Vec<f64>) -> (f64, f64) {
    py.allow_threads(|| invariacore_core::rank_sheaf::fit_theil_sen_edge(&x_u, &x_v))
}

#[pyfunction]
fn l1_sheaf_energy(py: Python<'_>, edges: Vec<(usize, usize, f64, f64)>, state: Vec<f64>) -> f64 {
    py.allow_threads(|| invariacore_core::rank_sheaf::l1_sheaf_energy(&edges, &state))
}

#[pyfunction]
fn conformal_rank_pvalue(py: Python<'_>, cal_scores: Vec<f64>, test_score: f64) -> f64 {
    py.allow_threads(|| {
        invariacore_core::rank_sheaf::conformal_rank_pvalue(&cal_scores, test_score)
    })
}

#[pymodule]
fn _core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    for f in [
        wrap_pyfunction!(diffuse_common_mode, m)?,
        wrap_pyfunction!(fdia_step, m)?,
        wrap_pyfunction!(sheaf_energy, m)?,
        wrap_pyfunction!(check_seven_si, m)?,
        wrap_pyfunction!(cpg_step, m)?,
        wrap_pyfunction!(aci_update, m)?,
        wrap_pyfunction!(nash_update, m)?,
        wrap_pyfunction!(inject_fdia_step, m)?,
        wrap_pyfunction!(inject_apt_drift, m)?,
        wrap_pyfunction!(inject_resonance, m)?,
        wrap_pyfunction!(arrhenius_ctd, m)?,
        wrap_pyfunction!(betz_residual, m)?,
        wrap_pyfunction!(yaw_invariant, m)?,
        wrap_pyfunction!(project_health_monotonic, m)?,
        wrap_pyfunction!(mule_guard_step, m)?,
        wrap_pyfunction!(macro_cash_witness, m)?,
        wrap_pyfunction!(id_recycling_step, m)?,
        wrap_pyfunction!(unique_id_entropy, m)?,
        wrap_pyfunction!(solve_minimax_nash, m)?,
        wrap_pyfunction!(decouple_macro_seasonality, m)?,
        wrap_pyfunction!(tripartite_sheaf_obstruction, m)?,
        wrap_pyfunction!(emit_smt2, m)?,
        wrap_pyfunction!(emit_lean4, m)?,
        wrap_pyfunction!(sheaf_schrodinger_localize, m)?,
        wrap_pyfunction!(fit_theil_sen_edge, m)?,
        wrap_pyfunction!(l1_sheaf_energy, m)?,
        wrap_pyfunction!(conformal_rank_pvalue, m)?,
    ] {
        m.add_function(f)?;
    }
    m.add_class::<RankEProcess>()?;
    Ok(())
}
