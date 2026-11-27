pub mod dim_net;
pub mod sheaf_net;
pub mod spectral_net;
pub mod spectral_rmt;
pub mod tape;

pub use dim_net::DimInvariantNet;
pub use invariacore_core::cert;
pub use sheaf_net::SheafGuard;
pub use spectral_net::SpectralObserverNet;
pub use spectral_rmt::{
    log_det_zeta, spectral_zeta, symmetric_eigenvalues, wigner_gue_vs_poisson_score,
};
pub use tape::{AdamState, Tape};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tier2_models_and_adversarial_game() {
        let healthy = vec![vec![10.0, 10.0, 10.0], vec![12.0, 12.0, 12.0]];
        let mut sg = SheafGuard::new(vec![(0, 1), (1, 2)]);
        sg.fit(&healthy, 25, 0.02, true);
        assert!(!sg.predict_anomaly(&[11.0, 11.0, 11.0]));
        assert!(sg.predict_anomaly(&[11.0, 11.0, 28.0]));

        let mut dn = DimInvariantNet::new(3, 2);
        dn.fit(&healthy, 25, 0.02, true);
        assert!(dn.residual(&[10.0, 10.0, 10.0]) < dn.residual(&[10.0, 10.0, 90.0]));

        let seqs = vec![vec![0.0; 24], vec![0.01; 24]];
        let mut sn = SpectralObserverNet::new(0.3, 0.2);
        sn.fit(&seqs, 20, 0.01, true);
        let resonant: Vec<f64> = (0..24).map(|t| (t as f64 * sn.omega).sin()).collect();
        assert!(sn.innovation_energy(&resonant) > sn.innovation_energy(&seqs[0]));
    }
}
