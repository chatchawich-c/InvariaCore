#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod antipodal_coincidence;
pub mod conformal_aci;
pub mod drift_filter;
pub mod fdia_observer;
pub mod game_guard;
pub mod goertzel_cpg;
pub mod phase_braid;
pub mod redteam;
pub mod seven_si;
pub mod sheaf_auditor;
pub mod sheaf_curvature;
pub mod sheaf_schrodinger;
pub mod span_guard;
pub mod thermal_spanguard;
pub mod zerosum_thermal;
pub const R_GAS: f64 = 8.314_462_6;
pub use crate::sheaf_schrodinger::CellularSheafLaplacian;
pub use core_nonparam::rank_eprocess::RankEProcess;

#[cfg(feature = "physics")]
pub mod aero;
#[cfg(feature = "physics")]
pub mod monotonic;
#[cfg(feature = "physics")]
pub mod symmetry;
#[cfg(feature = "physics")]
pub mod thermal;

#[cfg(feature = "finance")]
pub mod finance;

#[cfg(feature = "audit")]
pub mod audit;

#[cfg(feature = "std")]
pub mod cert;
#[cfg(feature = "std")]
pub mod rank_sheaf;
