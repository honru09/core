# pq-bench

Clean-room, zero-dependency Rust benchmark harness for hash-based
post-quantum signature schemes, built for RFC-003 / issue #11.

## Schemes

- **WOTS+** (w = 16, SHA-256, checksum): 32 B public key, 2,144 B signature, one-time.
- **XMSS-style Merkle-tree OTS** (WOTS+ leaves + authentication path):
  32 B public key (Merkle root), signature 2,468 B at height 10 (1,024 signatures),
  2,532 B at height 12 (4,096 signatures). Leaf reuse is refused by construction
  (`sign` returns `None` once the tree is exhausted).

SHA-256 is implemented in-crate (FIPS 180-4, verified against NIST vectors),
so the crate has **zero external dependencies** and trivially satisfies the
Gate G0 license audit (`deny.toml`).

This is a measurement harness, not production cryptography: keys are derived
deterministically from a seed for reproducibility and no side-channel
hardening is claimed. SLH-DSA/SPHINCS+ is not implemented; the WOTS+/XMSS
numbers bound the hash-based design space RFC-003 is evaluating.

## Run

```bash
cargo test --workspace --locked
cargo run --release -p pq-bench
```

Output is a Markdown table plus a JSON array: public-key and signature sizes,
keygen/sign/verify latency, verify latency per 1,000 signatures, and the
verify working-set size. A sample run is in `RESULTS.md`.

Tests cover SHA-256 known vectors, sign/verify round-trips, and
tamper/forgery rejection (modified message, modified signature,
modified authentication path, wrong index, wrong key) for every scheme.
