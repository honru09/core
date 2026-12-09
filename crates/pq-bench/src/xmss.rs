//! XMSS-style Merkle-tree one-time signatures: 2^height WOTS+ leaves,
//! public key is the Merkle root, signature carries the leaf index,
//! the WOTS+ signature and the authentication path.

use crate::sha256::{hash_pair, sha256};
use crate::wots::{verify as wots_verify, WotsKeyPair, WotsSignature, WOTS_SIG_BYTES};

pub struct XmssKeyPair {
    height: u32,
    leaves: Vec<WotsKeyPair>,
    tree: Vec<[u8; 32]>, // heap layout, tree[1] = root
    pub public_key: [u8; 32],
    next_index: u32,
}

pub struct XmssSignature {
    pub index: u32,
    pub wots: WotsSignature,
    pub auth_path: Vec<[u8; 32]>,
}

impl XmssSignature {
    pub fn byte_len(&self) -> usize {
        4 + WOTS_SIG_BYTES + self.auth_path.len() * 32
    }
}

fn leaf_seed(master: &[u8; 32], index: u32) -> [u8; 32] {
    let mut buf = [0u8; 37];
    buf[0] = 0x01;
    buf[1..33].copy_from_slice(master);
    buf[33..].copy_from_slice(&index.to_be_bytes());
    sha256(&buf)
}

impl XmssKeyPair {
    pub fn from_seed(master: [u8; 32], height: u32) -> Self {
        let n = 1usize << height;
        let leaves: Vec<WotsKeyPair> = (0..n as u32)
            .map(|i| WotsKeyPair::from_seed(leaf_seed(&master, i)))
            .collect();
        let mut tree = vec![[0u8; 32]; 2 * n];
        for i in 0..n {
            tree[n + i] = leaves[i].public_key;
        }
        for i in (1..n).rev() {
            tree[i] = hash_pair(&tree[2 * i], &tree[2 * i + 1]);
        }
        let public_key = tree[1];
        Self { height, leaves, tree, public_key, next_index: 0 }
    }

    pub fn capacity(&self) -> u32 {
        1 << self.height
    }

    /// Sign with the next unused leaf. Returns None when the tree is exhausted
    /// (reusing a WOTS+ leaf would leak chain intermediates).
    pub fn sign(&mut self, msg: &[u8]) -> Option<XmssSignature> {
        let index = self.next_index;
        if index >= self.capacity() {
            return None;
        }
        self.next_index += 1;
        let wots = self.leaves[index as usize].sign(msg);
        let n = 1usize << self.height;
        let mut node = n + index as usize;
        let mut auth_path = Vec::with_capacity(self.height as usize);
        while node > 1 {
            auth_path.push(self.tree[node ^ 1]);
            node /= 2;
        }
        Some(XmssSignature { index, wots, auth_path })
    }
}

pub fn verify(public_key: &[u8; 32], height: u32, msg: &[u8], sig: &XmssSignature) -> bool {
    if sig.index >= (1u32 << height) || sig.auth_path.len() != height as usize {
        return false;
    }
    // Recover leaf public key candidate by checking WOTS+ against each
    // possible leaf is impossible; instead recompute leaf pk from signature:
    // wots::verify needs the leaf pk, so derive it via chain completion.
    let leaf_pk = match crate::wots::recover_public_key(msg, &sig.wots) {
        Some(pk) => pk,
        None => return false,
    };
    let _ = wots_verify; // (kept for API symmetry; recovery subsumes it)
    let mut node = leaf_pk;
    let mut idx = sig.index;
    for sibling in &sig.auth_path {
        node = if idx % 2 == 0 {
            hash_pair(&node, sibling)
        } else {
            hash_pair(sibling, &node)
        };
        idx /= 2;
    }
    &node == public_key
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_multiple_leaves() {
        let mut kp = XmssKeyPair::from_seed([3u8; 32], 4);
        for i in 0..16 {
            let msg = format!("tx {i}");
            let sig = kp.sign(msg.as_bytes()).unwrap();
            assert_eq!(sig.byte_len(), 4 + WOTS_SIG_BYTES + 4 * 32);
            assert!(verify(&kp.public_key, 4, msg.as_bytes(), &sig));
        }
        assert!(kp.sign(b"one too many").is_none());
    }

    #[test]
    fn tampered_message_rejected() {
        let mut kp = XmssKeyPair::from_seed([3u8; 32], 4);
        let sig = kp.sign(b"pay 10").unwrap();
        assert!(!verify(&kp.public_key, 4, b"pay 10000", &sig));
    }

    #[test]
    fn tampered_auth_path_rejected() {
        let mut kp = XmssKeyPair::from_seed([3u8; 32], 4);
        let mut sig = kp.sign(b"pay 10").unwrap();
        sig.auth_path[0][0] ^= 1;
        assert!(!verify(&kp.public_key, 4, b"pay 10", &sig));
    }

    #[test]
    fn wrong_index_rejected() {
        let mut kp = XmssKeyPair::from_seed([3u8; 32], 4);
        let mut sig = kp.sign(b"pay 10").unwrap();
        sig.index = 5;
        assert!(!verify(&kp.public_key, 4, b"pay 10", &sig));
    }
}
