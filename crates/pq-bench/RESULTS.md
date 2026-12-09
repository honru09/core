# pq-bench results (RFC-003)

| Scheme | PK (B) | Sig (B) | Keygen (ms) | Sign (ms) | Verify (ms) | Verify x1000 (ms) | Verify peak (KiB) |
|---|---:|---:|---:|---:|---:|---:|---:|
| WOTS+ (w=16, SHA-256) | 32 | 2144 | 0.63 | 0.374 | 0.328 | 327.6 | 2.16 |
| XMSS-style (h=10, 1024 sigs) | 32 | 2468 | 636.85 | 0.286 | 0.335 | 334.8 | 2.47 |
| XMSS-style (h=12, 4096 sigs) | 32 | 2532 | 2672.17 | 0.356 | 0.489 | 488.5 | 2.54 |

```json
[
  {"scheme": "WOTS+ (w=16, SHA-256)", "pk_bytes": 32, "sig_bytes": 2144, "keygen_ms": 0.627, "sign_ms": 0.3741, "verify_ms": 0.3276, "verify_1000_ms": 327.59, "verify_peak_kib": 2.156},
  {"scheme": "XMSS-style (h=10, 1024 sigs)", "pk_bytes": 32, "sig_bytes": 2468, "keygen_ms": 636.850, "sign_ms": 0.2864, "verify_ms": 0.3348, "verify_1000_ms": 334.75, "verify_peak_kib": 2.473},
  {"scheme": "XMSS-style (h=12, 4096 sigs)", "pk_bytes": 32, "sig_bytes": 2532, "keygen_ms": 2672.171, "sign_ms": 0.3565, "verify_ms": 0.4885, "verify_1000_ms": 488.50, "verify_peak_kib": 2.535}
]
```
