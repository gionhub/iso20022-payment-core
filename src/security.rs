//! Optional lightweight security helpers for ISO 20022 XML.
//!
//! This module is enabled with the `security` feature.
//! It does not implement XMLDSig, PKCS#12 handling or productive signature validation.

use sha2::{Digest as ShaDigest, Sha256};
use subtle::ConstantTimeEq;
use zeroize::Zeroize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DigestValue(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fingerprint(pub String);

#[derive(Debug, PartialEq, Eq)]
pub struct SecureBuffer(Vec<u8>);

pub struct Digest;

impl Digest {
    pub fn sha256_hex(input: &[u8]) -> DigestValue {
        let mut hasher = Sha256::new();
        hasher.update(input);
        let result = hasher.finalize();

        DigestValue(hex::encode(result))
    }

    pub fn xml_sha256(xml: &str) -> DigestValue {
        Self::sha256_hex(xml.as_bytes())
    }

    pub fn fingerprint(input: &[u8]) -> Fingerprint {
        let digest = Self::sha256_hex(input);
        Fingerprint(digest.0)
    }

    pub fn xml_fingerprint(xml: &str) -> Fingerprint {
        Self::fingerprint(xml.as_bytes())
    }

    pub fn verify(expected: &DigestValue, actual: &DigestValue) -> crate::Result<()> {
        if expected.0.as_bytes().ct_eq(actual.0.as_bytes()).into() {
            Ok(())
        } else {
            Err(crate::Iso20022Error::Security(
                "digest mismatch".to_string(),
            ))
        }
    }
}

impl SecureBuffer {
    pub fn new(value: Vec<u8>) -> Self {
        Self(value)
    }

    pub fn from_slice(value: &[u8]) -> Self {
        Self(value.to_vec())
    }

    pub fn expose(&self) -> &[u8] {
        &self.0
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl Drop for SecureBuffer {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_hex_is_stable_for_same_input() {
        let first = Digest::sha256_hex(b"iso20022");
        let second = Digest::sha256_hex(b"iso20022");

        assert_eq!(first, second);
        assert_eq!(first.0.len(), 64);
    }

    #[test]
    fn xml_sha256_changes_when_xml_changes() {
        let original = "<Document><MsgId>MSG-001</MsgId></Document>";
        let tampered = "<Document><MsgId>MSG-002</MsgId></Document>";

        let original_digest = Digest::xml_sha256(original);
        let tampered_digest = Digest::xml_sha256(tampered);

        assert_ne!(original_digest, tampered_digest);
    }

    #[test]
    fn verify_accepts_equal_digest_values() {
        let expected = Digest::sha256_hex(b"same");
        let actual = Digest::sha256_hex(b"same");

        assert!(Digest::verify(&expected, &actual).is_ok());
    }

    #[test]
    fn verify_rejects_different_digest_values() {
        let expected = Digest::sha256_hex(b"expected");
        let actual = Digest::sha256_hex(b"actual");

        assert!(Digest::verify(&expected, &actual).is_err());
    }

    #[test]
    fn secure_buffer_exposes_bytes_before_drop() {
        let buffer = SecureBuffer::from_slice(b"secret-xml-fragment");

        assert_eq!(buffer.len(), 19);
        assert_eq!(buffer.expose(), b"secret-xml-fragment");
        assert!(!buffer.is_empty());
    }

    #[test]
    fn fingerprint_uses_sha256_hex_representation() {
        let fingerprint = Digest::fingerprint(b"iso20022");

        assert_eq!(fingerprint.0.len(), 64);
    }
}
