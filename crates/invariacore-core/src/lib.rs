#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod conformal_aci;
pub mod drift_filter;
pub mod fdia_observer;
pub mod game_guard;
pub mod goertzel_cpg;
pub mod redteam;
pub mod seven_si;
pub mod sheaf_auditor;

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
