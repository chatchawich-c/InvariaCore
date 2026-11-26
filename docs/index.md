# InvariaCore v0.2.1

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.24570209.svg)](https://doi.org/10.5281/zenodo.24570209)

**InvariaCore** is a standalone Pure-Rust (`#![no_std]`) white-box cyber-physical security and invariant engine designed to operate alongside `AnemoCore` and `AetioCore` with zero cross-dependency.

## Key Guarantees
- **Compiled Wheel Size:** `< 5 MiB` across Linux, macOS, and Windows.
- **Memory Ceiling:** Peak RSS `<= 150.0 MiB` via zero-copy slices and GIL-free Rust execution.
- **Cross-Domain Packs:** `physics` (SCADA/Grid), `finance` (AML/Macro Cash), and `audit` (Claims ID Recycling).

*Supported by EU Erasmus+ CBHE ECO-WIND (Grant No. `ERASMUS-EDU-2025-CBHE-101177220`).*
