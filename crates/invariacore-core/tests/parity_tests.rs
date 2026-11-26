use invariacore_core::aero::betz_residual;
use invariacore_core::audit::{unique_id_entropy, IdRecyclingGuard};
use invariacore_core::conformal_aci::ConformalAci;
use invariacore_core::drift_filter::{diffuse_common_mode, GraphEdge};
use invariacore_core::fdia_observer::{FdiaInput, FdiaObserver};
use invariacore_core::finance::{macro_cash_witness, ZeroCapacitanceGuard};
use invariacore_core::game_guard::NashGameGuard;
use invariacore_core::goertzel_cpg::GoertzelCpg;
use invariacore_core::monotonic::pava_nonincreasing;
use invariacore_core::redteam::RedTeamInjector;
use invariacore_core::seven_si::SevenSiEngine;
use invariacore_core::sheaf_auditor::{SheafAuditor, SheafEdge};
use invariacore_core::symmetry::yaw_invariant;
use invariacore_core::thermal::arrhenius_ctd;

#[test]
fn test_layer0_drift_decoupling() {
    let edges = [
        GraphEdge {
            u: 0,
            v: 1,
            weight: 1.0,
        },
        GraphEdge {
            u: 1,
            v: 2,
            weight: 1.0,
        },
    ];
    let uniform = diffuse_common_mode(&[10.0, 10.0, 10.0], &edges, 1.0, 20);
    assert!(uniform.local_residual.iter().all(|&r| r.abs() < 1e-12));

    let spike = diffuse_common_mode(&[10.0, 10.0, 22.0], &edges, 1.0, 20);
    assert!(spike.local_residual[2] > 3.0);
}

#[test]
fn test_layer1_fdia_minus_24_5c() {
    let mut obs = FdiaObserver::new(65.0);
    let r = obs.step(FdiaInput {
        temp_meas_c: 40.5, // -24.5 C thermal suppression
        temp_amb_c: 20.0,
        p_loss_kw: 20.25,
        v_meas_ms: 8.0,
        v_wake_ref_ms: 8.1,
        dt_sec: 0.1,
    });
    assert!(r.is_fdia_alert);
    assert!(r.r_thermal_kw > 8.5);
    assert!((r.virtual_temp_c - 65.0).abs() < 0.1);
}

#[test]
fn test_layer2_sheaf_localization() {
    let auditor = SheafAuditor::new(
        3,
        vec![
            SheafEdge {
                u: 0,
                v: 1,
                f_u: 1.0,
                f_v: 1.0,
            },
            SheafEdge {
                u: 1,
                v: 2,
                f_u: 1.0,
                f_v: 1.0,
            },
        ],
    );
    let clean = auditor.audit(&[15.0, 15.0, 15.0], 0.5);
    assert!(clean.dirichlet_energy < 1e-12);

    let spoof = auditor.audit(&[15.0, 15.0, 25.0], 0.5);
    assert!(spoof.obstructed_nodes.contains(&2));
}

#[test]
fn test_layer3_seven_si_apt_drift() {
    let mut eng = SevenSiEngine::new(vec![1.0, -1.0, 0.0, 0.0, 1.0, -1.0], 2, 3);
    assert_eq!(eng.effective_rank(1e-9), 2);
    let drift_sig = RedTeamInjector::inject_apt_drift(&[10.0; 120], 10, 0.02);
    let mut last_drift = 0.0;
    for &val in &drift_sig {
        let rep = eng.evaluate(&[val, 10.0, 10.0], 0.5);
        last_drift = rep.max_drift;
    }
    assert!(last_drift > 50.0);
}

#[test]
fn test_layer4_goertzel_cpg_resonance_vs_clean() {
    let mut cpg_clean = GoertzelCpg::new(1000.0, 2.518, 667);
    let mut clean_trips = 0;
    for i in 0..800 {
        let impulse = if i == 50 { 2.0 } else { 0.0 };
        if cpg_clean.step(impulse, 0.0).cyber_disconnect {
            clean_trips += 1;
        }
    }
    assert_eq!(clean_trips, 0);

    let mut cpg_atk = GoertzelCpg::new(1000.0, 2.518, 667);
    let sig = RedTeamInjector::inject_resonance(&[0.0; 900], 0, 1000.0, 2.518, 0.05);
    let tripped = sig.iter().any(|&x| cpg_atk.step(x, 0.0).cyber_disconnect);
    assert!(tripped);
}

#[test]
fn test_layer5_aci_and_layer6_nash() {
    let mut aci = ConformalAci::new(0.01, 0.005);
    aci.fit_calibration((1..=100).map(|x| x as f64).collect());
    let d_hi = aci.update(150.0);
    assert!(d_hi.is_alert);
    assert!(d_hi.alpha_t < 0.01);

    let mut nash = NashGameGuard::new(3, 0.5);
    nash.update(&[0.9, 0.1, 0.5]);
    assert!(nash.probs[1] > nash.probs[0]);
    assert!((nash.probs.iter().sum::<f64>() - 1.0).abs() < 1e-12);
}

#[test]
fn test_three_domain_packs() {
    let (_, total_ctd) = arrhenius_ctd(&[350.0, 360.0], 10.0, 80_000.0, 350.0);
    assert!(total_ctd > 20.0);

    let (mse, frac) = betz_residual(&[10.0], &[1.225], 1000.0, &[500_000.0]);
    assert!(mse > 0.0 && (frac - 1.0).abs() < 1e-12);

    let yaw = yaw_invariant(&[359.0], &[1.0], 3.0);
    assert!((yaw.delta_rad[0].to_degrees() + 2.0).abs() < 1e-9);

    let h = pava_nonincreasing(&[0.9, 0.7, 0.8, 0.5]);
    assert!(h.windows(2).all(|w| w[0] >= w[1] - 1e-12));

    let mut mule = ZeroCapacitanceGuard::new(0.95, 5.0);
    assert!(mule.step(100_000.0, 99_500.0, 50.0, 20_000.0).is_mule_alert);
    assert!(macro_cash_witness(1.6, 1.02, 1.01, 1.00) > 0.5);

    let mut aud = IdRecyclingGuard::new(2.0);
    assert!(aud.step(5.0, 2.0).is_padding_alert);
    assert!(unique_id_entropy(&[10, 10, 10]) > unique_id_entropy(&[28, 1, 1]));
}
