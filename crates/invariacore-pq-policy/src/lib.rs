//! Opt-in Hybrid / Post-Quantum Cryptography (PQC) Verification Policy & Downgrade Guard.
//!
//! Designed exclusively for boot-time / reload-time attestation of `.icso` artifacts
//! and MCP tool manifests — never called inside `#![no_std]` or `< 1 ms` PLC scan loops.
//!
//! **Security note:** This crate implements **zero** custom RSA, PQC, BigInt, or NTT
//! cryptography. All cryptographic signature verification is delegated to caller-supplied
//! audited/constant-time implementations behind the [`SignatureVerifier`] trait.

pub const SEED: u64 = 42;
pub const ICSO_EDGE_MAGIC: [u8; 4] = *b"ICSO";

/// Supported cryptographic algorithm suites for policy enforcement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlgorithmSuite {
    /// Legacy RSA-2048 (permitted solely during bounded migration in `LegacyCompat`).
    LegacyRsa2048,
    /// Hybrid X25519 + ML-KEM-768 key encapsulation / suite identifier.
    HybridX25519MlKem768,
    /// FIPS 204 ML-DSA-65 post-quantum signature suite.
    MlDsa65,
    /// FIPS 205 SLH-DSA-SHA2-128s stateless hash-based signature suite.
    SlhDsaSha2_128s,
}

impl AlgorithmSuite {
    pub const fn is_legacy(self) -> bool {
        matches!(self, Self::LegacyRsa2048)
    }

    pub const fn is_pqc_or_hybrid(self) -> bool {
        !self.is_legacy()
    }
}

/// Downgrade defense policy mode evaluated fail-closed at boot/reload time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyMode {
    /// Accepts only PQC or hybrid suites; rejects legacy suites immediately.
    StrictPqc,
    /// Accepts hybrid and PQC suites; rejects legacy-only RSA-2048 attestations.
    HybridTransition,
    /// Permits `LegacyRsa2048` only when `expires_at_epoch` is present and unexpired.
    LegacyCompat,
}

/// Fail-closed policy and provenance verification errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PqPolicyError {
    DowngradeRejected(AlgorithmSuite),
    MissingExpiryForLegacy,
    ExpiredLegacyKey {
        expires_at_epoch: u64,
        now_epoch: u64,
    },
    KemNotAllowed(AlgorithmSuite),
    InvalidHeader,
    ChecksumMismatch {
        expected: u32,
        actual: u32,
    },
    SignatureInvalid,
}

/// Trait hook implemented by audited/constant-time external signature verifiers.
pub trait SignatureVerifier {
    fn verify(
        &self,
        suite: AlgorithmSuite,
        public_key: &[u8],
        message: &[u8],
        signature: &[u8],
    ) -> Result<bool, PqPolicyError>;
}

/// Policy evaluator governing permitted Key Encapsulation Mechanisms (KEM).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KemPolicy {
    pub mode: PolicyMode,
}

impl KemPolicy {
    pub const fn new(mode: PolicyMode) -> Self {
        Self { mode }
    }

    /// Enforce KEM suite rules (fail-closed on downgrade or expired legacy migration window).
    pub fn check_suite(
        self,
        suite: AlgorithmSuite,
        expires_at_epoch: Option<u64>,
        now_epoch: u64,
    ) -> Result<(), PqPolicyError> {
        match (self.mode, suite) {
            (PolicyMode::StrictPqc, AlgorithmSuite::LegacyRsa2048)
            | (PolicyMode::HybridTransition, AlgorithmSuite::LegacyRsa2048) => {
                Err(PqPolicyError::DowngradeRejected(suite))
            }
            (PolicyMode::LegacyCompat, AlgorithmSuite::LegacyRsa2048) => {
                match expires_at_epoch {
                    None => Err(PqPolicyError::MissingExpiryForLegacy),
                    Some(exp) if now_epoch > exp => Err(PqPolicyError::ExpiredLegacyKey {
                        expires_at_epoch: exp,
                        now_epoch,
                    }),
                    Some(_) => Ok(()),
                }
            }
            (_, s) if s.is_pqc_or_hybrid() => Ok(()),
            _ => Err(PqPolicyError::KemNotAllowed(suite)),
        }
    }
}

/// Standard IEEE 802.3 CRC32 (polynomial `0xEDB88320`) for artifact integrity checks.
pub fn crc32_ieee(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Provenance envelope describing a signed `.icso` artifact (boot/reload verification).
#[derive(Debug, Clone)]
pub struct ArtifactProvenance<'a> {
    pub suite: AlgorithmSuite,
    pub expires_at_epoch: Option<u64>,
    pub expected_crc32: u32,
    pub public_key: &'a [u8],
    pub signature: &'a [u8],
}

/// Provenance envelope describing a signed MCP tool manifest (boot/reload verification).
#[derive(Debug, Clone)]
pub struct McpToolManifest<'a> {
    pub tool_id: &'a str,
    pub suite: AlgorithmSuite,
    pub expires_at_epoch: Option<u64>,
    pub expected_crc32: u32,
    pub manifest_bytes: &'a [u8],
    pub public_key: &'a [u8],
    pub signature: &'a [u8],
}

/// Verify an `.icso` artifact's header magic, CRC32, downgrade policy, and signature hook.
pub fn verify_artifact_provenance<V: SignatureVerifier>(
    policy: KemPolicy,
    artifact_bytes: &[u8],
    prov: &ArtifactProvenance<'_>,
    verifier: &V,
    now_epoch: u64,
) -> Result<(), PqPolicyError> {
    if artifact_bytes.len() < 32 || artifact_bytes[0..4] != ICSO_EDGE_MAGIC {
        return Err(PqPolicyError::InvalidHeader);
    }
    let actual_crc = crc32_ieee(artifact_bytes);
    if actual_crc != prov.expected_crc32 {
        return Err(PqPolicyError::ChecksumMismatch {
            expected: prov.expected_crc32,
            actual: actual_crc,
        });
    }
    policy.check_suite(prov.suite, prov.expires_at_epoch, now_epoch)?;
    let ok = verifier.verify(prov.suite, prov.public_key, artifact_bytes, prov.signature)?;
    if !ok {
        return Err(PqPolicyError::SignatureInvalid);
    }
    Ok(())
}

/// Verify an MCP tool manifest's CRC32, downgrade policy, and signature hook (fail-closed).
pub fn verify_mcp_manifest<V: SignatureVerifier>(
    policy: KemPolicy,
    manifest: &McpToolManifest<'_>,
    verifier: &V,
    now_epoch: u64,
) -> Result<(), PqPolicyError> {
    if manifest.tool_id.is_empty() || manifest.manifest_bytes.is_empty() {
        return Err(PqPolicyError::InvalidHeader);
    }
    let actual_crc = crc32_ieee(manifest.manifest_bytes);
    if actual_crc != manifest.expected_crc32 {
        return Err(PqPolicyError::ChecksumMismatch {
            expected: manifest.expected_crc32,
            actual: actual_crc,
        });
    }
    policy.check_suite(manifest.suite, manifest.expires_at_epoch, now_epoch)?;
    let ok = verifier.verify(
        manifest.suite,
        manifest.public_key,
        manifest.manifest_bytes,
        manifest.signature,
    )?;
    if !ok {
        return Err(PqPolicyError::SignatureInvalid);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockVerifier {
        accept: bool,
    }

    impl SignatureVerifier for MockVerifier {
        fn verify(
            &self,
            _suite: AlgorithmSuite,
            public_key: &[u8],
            _message: &[u8],
            signature: &[u8],
        ) -> Result<bool, PqPolicyError> {
            Ok(self.accept && !public_key.is_empty() && !signature.is_empty())
        }
    }

    fn mock_icso_bytes() -> Vec<u8> {
        let mut buf = vec![0u8; 40];
        buf[0..4].copy_from_slice(&ICSO_EDGE_MAGIC);
        buf[32..40].copy_from_slice(&SEED.to_le_bytes());
        buf
    }

    #[test]
    fn hybrid_and_pqc_suites_pass_under_strict_and_transition() {
        let bytes = mock_icso_bytes();
        let crc = crc32_ieee(&bytes);
        let verifier = MockVerifier { accept: true };

        for mode in [PolicyMode::StrictPqc, PolicyMode::HybridTransition] {
            let policy = KemPolicy::new(mode);
            for suite in [
                AlgorithmSuite::HybridX25519MlKem768,
                AlgorithmSuite::MlDsa65,
                AlgorithmSuite::SlhDsaSha2_128s,
            ] {
                let prov = ArtifactProvenance {
                    suite,
                    expires_at_epoch: None,
                    expected_crc32: crc,
                    public_key: b"pk-bytes",
                    signature: b"sig-bytes",
                };
                assert_eq!(verify_artifact_provenance(policy, &bytes, &prov, &verifier, 1_700_000_000), Ok(()));
            }
        }
    }

    #[test]
    fn downgrade_to_legacy_rsa2048_is_rejected_fail_closed() {
        let bytes = mock_icso_bytes();
        let crc = crc32_ieee(&bytes);
        let verifier = MockVerifier { accept: true };
        let prov = ArtifactProvenance {
            suite: AlgorithmSuite::LegacyRsa2048,
            expires_at_epoch: Some(2_000_000_000),
            expected_crc32: crc,
            public_key: b"rsa-pk",
            signature: b"rsa-sig",
        };

        assert_eq!(
            verify_artifact_provenance(KemPolicy::new(PolicyMode::StrictPqc), &bytes, &prov, &verifier, 1_700_000_000),
            Err(PqPolicyError::DowngradeRejected(AlgorithmSuite::LegacyRsa2048))
        );
        assert_eq!(
            verify_artifact_provenance(KemPolicy::new(PolicyMode::HybridTransition), &bytes, &prov, &verifier, 1_700_000_000),
            Err(PqPolicyError::DowngradeRejected(AlgorithmSuite::LegacyRsa2048))
        );
    }

    #[test]
    fn legacy_compat_enforces_mandatory_unexpired_epoch() {
        let policy = KemPolicy::new(PolicyMode::LegacyCompat);
        assert_eq!(
            policy.check_suite(AlgorithmSuite::LegacyRsa2048, None, 1_700_000_000),
            Err(PqPolicyError::MissingExpiryForLegacy)
        );
        assert_eq!(
            policy.check_suite(AlgorithmSuite::LegacyRsa2048, Some(1_600_000_000), 1_700_000_000),
            Err(PqPolicyError::ExpiredLegacyKey {
                expires_at_epoch: 1_600_000_000,
                now_epoch: 1_700_000_000,
            })
        );
        assert_eq!(
            policy.check_suite(AlgorithmSuite::LegacyRsa2048, Some(1_800_000_000), 1_700_000_000),
            Ok(())
        );
    }

    #[test]
    fn checksum_header_and_signature_failures_are_fail_closed() {
        let bytes = mock_icso_bytes();
        let crc = crc32_ieee(&bytes);
        let ok_v = MockVerifier { accept: true };
        let bad_v = MockVerifier { accept: false };

        let prov = ArtifactProvenance {
            suite: AlgorithmSuite::MlDsa65,
            expires_at_epoch: None,
            expected_crc32: crc ^ 1,
            public_key: b"pk",
            signature: b"sig",
        };
        assert_eq!(
            verify_artifact_provenance(KemPolicy::new(PolicyMode::StrictPqc), &bytes, &prov, &ok_v, 100),
            Err(PqPolicyError::ChecksumMismatch {
                expected: crc ^ 1,
                actual: crc,
            })
        );

        let prov_ok_crc = ArtifactProvenance { expected_crc32: crc, ..prov };
        assert_eq!(
            verify_artifact_provenance(KemPolicy::new(PolicyMode::StrictPqc), b"BAD!", &prov_ok_crc, &ok_v, 100),
            Err(PqPolicyError::InvalidHeader)
        );
        assert_eq!(
            verify_artifact_provenance(KemPolicy::new(PolicyMode::StrictPqc), &bytes, &prov_ok_crc, &bad_v, 100),
            Err(PqPolicyError::SignatureInvalid)
        );

        let manifest_bytes = br#"{"tool":"plc_guard","version":"1.0"}"#;
        let m_crc = crc32_ieee(manifest_bytes);
        let m = McpToolManifest {
            tool_id: "plc_guard",
            suite: AlgorithmSuite::SlhDsaSha2_128s,
            expires_at_epoch: None,
            expected_crc32: m_crc,
            manifest_bytes,
            public_key: b"slh-pk",
            signature: b"slh-sig",
        };
        assert_eq!(
            verify_mcp_manifest(KemPolicy::new(PolicyMode::StrictPqc), &m, &ok_v, 100),
            Ok(())
        );
        let m_bad_crc = McpToolManifest { expected_crc32: m_crc ^ 0xFF, ..m };
        assert!(matches!(
            verify_mcp_manifest(KemPolicy::new(PolicyMode::StrictPqc), &m_bad_crc, &ok_v, 100),
            Err(PqPolicyError::ChecksumMismatch { .. })
        ));
    }
}
