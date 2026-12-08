//! Post-quantum primitives for coin and wallet code.
//!
//! These are thin byte-level wrappers over RustCrypto's FIPS 203 implementation.
//! The underlying crate has not been independently audited; do not present this
//! module as a security guarantee.

use ml_kem::kem::{Decapsulate, Encapsulate, Kem};
use ml_kem::{
    Ciphertext, DecapsulationKey, EncapsulationKey, KeyExport, KeyInit, MlKem768, TryKeyInit,
};

/// Size of an ML-KEM-768 encapsulation key (public key).
pub const MLKEM768_ENCAPSULATION_KEY_BYTES: usize = 1184;
/// Size of the serialized ML-KEM-768 decapsulation key (64-byte seed).
pub const MLKEM768_DECAPSULATION_KEY_BYTES: usize = 64;
/// Size of an ML-KEM-768 ciphertext.
pub const MLKEM768_CIPHERTEXT_BYTES: usize = 1088;
/// Size of the shared secret produced by ML-KEM-768.
pub const MLKEM768_SHARED_KEY_BYTES: usize = 32;

/// Errors returned by the wrappers in this module.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// A key had the wrong length or failed validation.
    InvalidKey,
    /// A ciphertext had the wrong length.
    InvalidCiphertext,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::InvalidKey => f.write_str("invalid ML-KEM key"),
            Error::InvalidCiphertext => f.write_str("invalid ML-KEM ciphertext"),
        }
    }
}

impl std::error::Error for Error {}

/// Generate an ML-KEM-768 keypair as `(encapsulation_key, decapsulation_key)`.
pub fn mlkem768_keypair() -> (Vec<u8>, Vec<u8>) {
    let (dk, ek) = MlKem768::generate_keypair();
    (ek.to_bytes().to_vec(), dk.to_bytes().to_vec())
}

/// Encapsulate a fresh shared secret to an ML-KEM-768 encapsulation key.
///
/// Returns `(ciphertext, shared_secret)`.
pub fn mlkem768_encapsulate(encapsulation_key: &[u8]) -> Result<(Vec<u8>, Vec<u8>), Error> {
    let ek = EncapsulationKey::<MlKem768>::new_from_slice(encapsulation_key)
        .map_err(|_| Error::InvalidKey)?;
    let (ciphertext, shared_secret) = ek.encapsulate();
    Ok((ciphertext.to_vec(), shared_secret.to_vec()))
}

/// Recover the shared secret from an ML-KEM-768 ciphertext.
///
/// Decapsulation of a corrupted but well-sized ciphertext does not fail: FIPS 203
/// specifies implicit rejection, which returns an unrelated secret instead.
pub fn mlkem768_decapsulate(decapsulation_key: &[u8], ciphertext: &[u8]) -> Result<Vec<u8>, Error> {
    let dk = DecapsulationKey::<MlKem768>::new_from_slice(decapsulation_key)
        .map_err(|_| Error::InvalidKey)?;
    let ciphertext =
        Ciphertext::<MlKem768>::try_from(ciphertext).map_err(|_| Error::InvalidCiphertext)?;
    Ok(dk.decapsulate(&ciphertext).to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mlkem768_round_trips_a_shared_key() {
        let (ek, dk) = mlkem768_keypair();
        assert_eq!(ek.len(), MLKEM768_ENCAPSULATION_KEY_BYTES);
        assert_eq!(dk.len(), MLKEM768_DECAPSULATION_KEY_BYTES);
        let (ciphertext, sender_secret) = mlkem768_encapsulate(&ek).unwrap();
        assert_eq!(ciphertext.len(), MLKEM768_CIPHERTEXT_BYTES);
        let receiver_secret = mlkem768_decapsulate(&dk, &ciphertext).unwrap();
        assert_eq!(sender_secret, receiver_secret);
        assert_eq!(sender_secret.len(), MLKEM768_SHARED_KEY_BYTES);
    }

    #[test]
    fn mlkem768_rejects_malformed_inputs() {
        let (ek, dk) = mlkem768_keypair();
        assert_eq!(mlkem768_encapsulate(&ek[..10]), Err(Error::InvalidKey));
        assert_eq!(mlkem768_encapsulate(&[]), Err(Error::InvalidKey));
        let (ciphertext, _) = mlkem768_encapsulate(&ek).unwrap();
        assert_eq!(
            mlkem768_decapsulate(&dk[..10], &ciphertext),
            Err(Error::InvalidKey)
        );
        assert_eq!(
            mlkem768_decapsulate(&dk, &ciphertext[..10]),
            Err(Error::InvalidCiphertext)
        );
    }

    #[test]
    fn mlkem768_corrupted_ciphertext_does_not_recover_the_secret() {
        let (ek, dk) = mlkem768_keypair();
        let (mut ciphertext, sender_secret) = mlkem768_encapsulate(&ek).unwrap();
        ciphertext[0] ^= 1;
        let receiver_secret = mlkem768_decapsulate(&dk, &ciphertext).unwrap();
        assert_ne!(sender_secret, receiver_secret);
    }
}
