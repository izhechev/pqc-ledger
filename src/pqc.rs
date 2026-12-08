//! Post-quantum primitives for coin and wallet code.
//!
//! These are thin byte-level wrappers over RustCrypto's FIPS 203 (ML-KEM) and
//! FIPS 204 (ML-DSA) implementations. The underlying crates have not been
//! independently audited; do not present this module as a security guarantee.

use ml_dsa::{Generate, Keypair, MlDsa65, Signature, Signer, SigningKey, Verifier, VerifyingKey};
use ml_kem::kem::{Decapsulate, Encapsulate, Kem};
use ml_kem::{
    Ciphertext, DecapsulationKey, EncapsulationKey, KeyExport, KeyInit, MlKem768, TryKeyInit,
};

/// Size of an ML-DSA-65 signature.
pub const MLDSA65_SIGNATURE_BYTES: usize = 2420;
/// Size of an ML-DSA-65 verifying key.
pub const MLDSA65_VERIFIYING_KEY_BYTES: usize = 1952;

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
    /// A signature was malformed or failed verification.
    InvalidSignature,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::InvalidKey => f.write_str("invalid post-quantum key"),
            Error::InvalidCiphertext => f.write_str("invalid post-quantum ciphertext"),
            Error::InvalidSignature => f.write_str("invalid post-quantum signature"),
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

pub fn mldsa65_keypair() -> (Vec<u8>, Vec<u8>) {
    let sk = SigningKey::<MlDsa65>::generate();
    (sk.verifying_key().encode().to_vec(), sk.to_bytes().to_vec())
}

pub fn mldsa65_sign(signing_key: &[u8], message: &[u8]) -> Result<Vec<u8>, Error> {
    let sk = <SigningKey<MlDsa65> as KeyInit>::new_from_slice(signing_key)
        .map_err(|_| Error::InvalidKey)?;
    let signature = sk.sign(message);
    Ok(signature.encode().to_vec())
}

pub fn mldsa65_verify(verifying_key: &[u8], message: &[u8], signature: &[u8]) -> Result<(), Error> {
    let vk =
        VerifyingKey::<MlDsa65>::new_from_slice(verifying_key).map_err(|_| Error::InvalidKey)?;
    let encoded = ml_dsa::EncodedSignature::<MlDsa65>::try_from(signature)
        .map_err(|_| Error::InvalidSignature)?;
    let signature = Signature::<MlDsa65>::decode(&encoded).ok_or(Error::InvalidSignature)?;
    vk.verify(message, &signature)
        .map_err(|_| Error::InvalidSignature)?;
    Ok(())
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

    #[test]
    fn mldsa65_round_trips_a_message() {
        let (verifying_key, signing_key) = mldsa65_keypair();
        assert_eq!(verifying_key.len(), MLDSA65_VERIFIYING_KEY_BYTES);
        let signature = mldsa65_sign(&signing_key, b"pqc-ledger").unwrap();
        mldsa65_verify(&verifying_key, b"pqc-ledger", &signature).unwrap();
    }

    #[test]
    fn mldsa65_rejects_bad_message_and_malformed_signature() {
        let (verifying_key, signing_key) = mldsa65_keypair();
        let signature = mldsa65_sign(&signing_key, b"pqc-ledger").unwrap();
        assert_eq!(
            mldsa65_verify(&verifying_key, b"pqc-ledger-v2", &signature),
            Err(Error::InvalidSignature)
        );
        assert_eq!(
            mldsa65_verify(&verifying_key, b"pqc-ledger", &[]),
            Err(Error::InvalidSignature)
        );
        assert_eq!(
            mldsa65_sign(&verifying_key, b"pqc-ledger"),
            Err(Error::InvalidKey)
        );
    }
}
