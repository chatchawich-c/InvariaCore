# `invariacore-pq-policy`

Opt-in Hybrid / Post-Quantum Cryptography (PQC) verification policy, downgrade defense, and provenance verifier for `.icso` artifacts and MCP tool manifests.

- **Dual License:** `MIT OR Apache-2.0` | `SEED = 42`
- **No Custom Cryptography:** Contains **zero** RSA, PQC, BigInt, or NTT implementations. Delegates signature checks to caller-supplied audited/constant-time verifiers via `SignatureVerifier`.
- **Hot-Path Isolation:** Intended solely for boot/reload attestation; adds zero dependencies to `invariacore-core` (`#![no_std]`) and does not touch `icso-plc-bridge` (`< 1 ms`).
- **Feature Gates (Default = Off):** `default = []`, `pqc-verify`, `ml-dsa-adapter`, `slh-dsa-adapter`.
