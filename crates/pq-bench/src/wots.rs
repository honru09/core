//! WOTS+ one-time signature, w = 16, SHA-256.
//! Message digest is 32 bytes = 64 base-16 digits; checksum needs 3 more
//! digits (max sum 64*15 = 960 < 16^3), so a signature is 67 chain values.

use crate::sha256::{hash_pair, sha256};

pub const W: u32 = 16;
pub const LEN1: usize = 64;
pub const LEN2: usize = 3;
pub const WOTS_LEN: usize = LEN1 + LEN2;
pub const WOTS_SIG_BYTES: usize = WOTS_LEN * 32;
pub const WOTS_PK_BYTES: usize = 32;

fn chain(mut x: [u8; 32], steps: u32) -> [u8; 32] {
    for _ in 0..steps {
        x = sha256(&x);
    }
    x
}

fn digits(msg: &[u8]) -> [u8; WOTS_LEN] {
    let digest = sha256(msg);
    let mut d = [0u8; WOTS_LEN];
    for i in 0..32 {
        d[2 * i] = digest[i] >> 4;
        d[2 * i + 1] = digest[i] & 0x0f;
    }
    let csum: u32 = d[..LEN1].iter().map(|&x| (W - 1) - x as u32).sum();
    d[LEN1] = (csum >> 8) as u8 & 0x0f;
    d[LEN1 + 1] = (csum >> 4) as u8 & 0x0f;
    d[LEN1 + 2] = csum as u8 & 0x0f;
    d
}

/// Deterministically derive the i-th secret chain start from a seed.
fn secret(seed: &[u8; 32], index: u32) -> [u8; 32] {
    let mut buf = [0u8; 36];
    buf[..32].copy_from_slice(seed);
    buf[32..].copy_from_slice(&index.to_be_bytes());
    sha256(&buf)
}

pub struct WotsKeyPair {
    seed: [u8; 32],
    pub public_key: [u8; 32],
}

pub struct WotsSignature(pub Vec<[u8; 32]>);

impl WotsSignature {
    pub fn to_bytes(&self) -> Vec<u8> {
        self.0.iter().flat_map(|c| c.iter().copied()).collect()
    }
}

impl WotsKeyPair {
    pub fn from_seed(seed: [u8; 32]) -> Self {
        let mut acc = [0u8; 32];
        for i in 0..WOTS_LEN {
            let end = chain(secret(&seed, i as u32), W - 1);
            acc = hash_pair(&acc, &end);
        }
        Self { seed, public_key: acc }
    }

    pub fn sign(&self, msg: &[u8]) -> WotsSignature {
        let d = digits(msg);
        WotsSignature(
            (0..WOTS_LEN)
                .map(|i| chain(secret(&self.seed, i as u32), d[i] as u32))
                .collect(),
        )
    }
}

/// Recover the leaf public key implied by a signature (chain completion).
pub fn recover_public_key(msg: &[u8], sig: &WotsSignature) -> Option<[u8; 32]> {
    if sig.0.len() != WOTS_LEN {
        return None;
    }
    let d = digits(msg);
    let mut acc = [0u8; 32];
    for i in 0..WOTS_LEN {
        let end = chain(sig.0[i], (W - 1) - d[i] as u32);
        acc = hash_pair(&acc, &end);
    }
    Some(acc)
}

pub fn verify(public_key: &[u8; 32], msg: &[u8], sig: &WotsSignature) -> bool {
    recover_public_key(msg, sig).as_ref() == Some(public_key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_sizes() {
        let kp = WotsKeyPair::from_seed([7u8; 32]);
        let sig = kp.sign(b"hello post-quantum");
        assert_eq!(sig.to_bytes().len(), WOTS_SIG_BYTES);
        assert!(verify(&kp.public_key, b"hello post-quantum", &sig));
    }

    #[test]
    fn tampered_message_rejected() {
        let kp = WotsKeyPair::from_seed([7u8; 32]);
        let sig = kp.sign(b"pay 10");
        assert!(!verify(&kp.public_key, b"pay 10000", &sig));
    }

    #[test]
    fn tampered_signature_rejected() {
        let kp = WotsKeyPair::from_seed([7u8; 32]);
        let mut sig = kp.sign(b"pay 10");
        sig.0[0][0] ^= 1;
        assert!(!verify(&kp.public_key, b"pay 10", &sig));
    }

    #[test]
    fn wrong_key_rejected() {
        let kp = WotsKeyPair::from_seed([7u8; 32]);
        let other = WotsKeyPair::from_seed([8u8; 32]);
        let sig = kp.sign(b"pay 10");
        assert!(!verify(&other.public_key, b"pay 10", &sig));
    }
}
