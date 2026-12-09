//! Clean-room, zero-dependency benchmark harness for hash-based
//! post-quantum signature schemes, built to inform RFC-003.
//!
//! Schemes implemented from first principles on top of a self-contained
//! SHA-256 (FIPS 180-4):
//! - **WOTS+** (Winternitz one-time signature, w = 16, with checksum)
//! - **XMSS-style Merkle-tree OTS** (WOTS+ leaves + authentication path)
//!
//! This is a measurement harness, not production cryptography: secret
//! material is derived deterministically from a seed for reproducibility,
//! and no side-channel hardening is claimed.

pub mod sha256;
pub mod wots;
pub mod xmss;

pub use sha256::sha256;
pub use wots::{WotsKeyPair, WotsSignature, WOTS_LEN, WOTS_SIG_BYTES};
pub use xmss::{XmssKeyPair, XmssSignature};
