//! Formal verification certificate emitter for InvariaCore.
//!
//! Emits SMT-LIB2 (`emit_smt2`) and Lean 4 (`emit_lean4`) proof obligations
//! certifying Null-Space Collapse (`sigma_min > 0`), Account Conservation
//! (`|balance_delta| <= eps`), and Nash Inspection Payoff (`nash_payoff <= 0`).

use std::fmt::Write as _;

/// Unified `*Core Standard v1.0` formal certificate emitter trait.
pub trait CertificateEmitter {
    /// Emit an SMT-LIB2 verification script for Z3 / cvc5.
    fn emit_smt2(&self) -> String;

    /// Emit a Lean 4 theorem and proof skeleton.
    fn emit_lean4(&self) -> String;
}

/// Cyber-physical, conservation, and Nash equilibrium certificate parameters.
#[derive(Clone, Copy, Debug)]
pub struct InvariaCertificate {
    /// Minimum singular value / spectral gap (> 0 certifies null-space collapse resistance).
    pub sigma_min: f64,
    /// Account balance conservation residual |In - Out - Fee - DeltaB|.
    pub balance_delta: f64,
    /// Expected adversary payoff under defender mixed strategy p* (<= 0.0).
    pub nash_payoff: f64,
}

impl Default for InvariaCertificate {
    fn default() -> Self {
        Self {
            sigma_min: 0.15,
            balance_delta: 0.0,
            nash_payoff: -0.05,
        }
    }
}

impl CertificateEmitter for InvariaCertificate {
    fn emit_smt2(&self) -> String {
        let mut s = String::with_capacity(1024);
        let _ = writeln!(s, "; InvariaCore Formal Certificate (SMT-LIB2)");
        let _ = writeln!(s, "(set-logic QF_NRA)");
        let _ = writeln!(s, "(declare-const sigma_min Real)");
        let _ = writeln!(s, "(declare-const balance_delta Real)");
        let _ = writeln!(s, "(declare-const nash_payoff Real)");
        let _ = writeln!(s, "(assert (= sigma_min {:.12}))", self.sigma_min);
        let _ = writeln!(s, "(assert (= balance_delta {:.12}))", self.balance_delta);
        let _ = writeln!(s, "(assert (= nash_payoff {:.12}))", self.nash_payoff);
        let _ = writeln!(
            s,
            "; Null-space collapse (sigma_min > 0), conservation (balance_delta = 0), Nash payoff <= 0"
        );
        let _ = writeln!(s, "(assert (> sigma_min 0.0))");
        let _ = writeln!(
            s,
            "(assert (and (>= balance_delta (- 0.000001)) (<= balance_delta 0.000001)))"
        );
        let _ = writeln!(s, "(assert (<= nash_payoff 0.0))");
        let _ = writeln!(s, "(check-sat)");
        s
    }

    fn emit_lean4(&self) -> String {
        let mut s = String::with_capacity(1024);
        let _ = writeln!(s, "-- InvariaCore Formal Certificate (Lean 4)");
        let _ = writeln!(s, "namespace InvariaCore.Cert");
        let _ = writeln!(s, "def sigmaMin : Float := {:.12}", self.sigma_min);
        let _ = writeln!(s, "def balanceDelta : Float := {:.12}", self.balance_delta);
        let _ = writeln!(s, "def nashPayoff : Float := {:.12}", self.nash_payoff);
        let _ = writeln!(
            s,
            "theorem null_space_collapse : sigmaMin > 0.0 := by native_decide"
        );
        let _ = writeln!(
            s,
            "theorem account_conservation : balanceDelta >= -1e-6 && balanceDelta <= 1e-6 := by native_decide"
        );
        let _ = writeln!(
            s,
            "theorem nash_payoff_nonpos : nashPayoff <= 0.0 := by native_decide"
        );
        let _ = writeln!(s, "end InvariaCore.Cert");
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invaria_certificate_emitter() {
        let cert = InvariaCertificate::default();
        let smt = cert.emit_smt2();
        let lean = cert.emit_lean4();
        assert!(smt.contains("(assert (> sigma_min 0.0))"));
        assert!(smt.contains("(assert (<= nash_payoff 0.0))"));
        assert!(smt.contains("(check-sat)"));
        assert!(lean.contains("theorem null_space_collapse"));
        assert!(lean.contains("theorem account_conservation"));
        assert!(lean.contains("theorem nash_payoff_nonpos"));
    }
}
