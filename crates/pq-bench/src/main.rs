//! Benchmark runner: prints a Markdown table and a JSON object with
//! reproducible measurements for WOTS+ and XMSS-style signatures.

use pq_bench::wots::{verify as wots_verify, WotsKeyPair, WOTS_PK_BYTES, WOTS_SIG_BYTES};
use pq_bench::xmss::{verify as xmss_verify, XmssKeyPair};
use std::time::Instant;

struct Row {
    scheme: String,
    pk_bytes: usize,
    sig_bytes: usize,
    keygen_ms: f64,
    sign_ms: f64,
    verify_ms: f64,
    verify_peak_kib: f64,
}

fn bench_wots(iters: usize) -> Row {
    let t = Instant::now();
    let kp = WotsKeyPair::from_seed([42u8; 32]);
    let keygen_ms = t.elapsed().as_secs_f64() * 1e3;

    let msg = b"benchmark transaction payload";
    let t = Instant::now();
    let mut sig = kp.sign(msg);
    for _ in 1..iters {
        sig = kp.sign(msg);
    }
    let sign_ms = t.elapsed().as_secs_f64() * 1e3 / iters as f64;

    let t = Instant::now();
    let mut ok = false;
    for _ in 0..iters {
        ok = wots_verify(&kp.public_key, msg, &sig);
    }
    let verify_ms = t.elapsed().as_secs_f64() * 1e3 / iters as f64;
    assert!(ok);
    Row {
        scheme: "WOTS+ (w=16, SHA-256)".into(),
        pk_bytes: WOTS_PK_BYTES,
        sig_bytes: WOTS_SIG_BYTES,
        keygen_ms,
        sign_ms,
        verify_ms,
        // Working set: signature + one chain value + accumulator.
        verify_peak_kib: (WOTS_SIG_BYTES + 64) as f64 / 1024.0,
    }
}

fn bench_xmss(height: u32, iters: usize) -> Row {
    let t = Instant::now();
    let mut kp = XmssKeyPair::from_seed([43u8; 32], height);
    let keygen_ms = t.elapsed().as_secs_f64() * 1e3;

    let msg = b"benchmark transaction payload";
    let sign_iters = iters.min(kp.capacity() as usize);
    let t = Instant::now();
    let mut sig = kp.sign(msg).unwrap();
    for _ in 1..sign_iters {
        sig = kp.sign(msg).unwrap();
    }
    let sign_ms = t.elapsed().as_secs_f64() * 1e3 / sign_iters as f64;
    let sig_bytes = sig.byte_len();

    let t = Instant::now();
    let mut ok = false;
    for _ in 0..iters {
        ok = xmss_verify(&kp.public_key, height, msg, &sig);
    }
    let verify_ms = t.elapsed().as_secs_f64() * 1e3 / iters as f64;
    assert!(ok);
    Row {
        scheme: format!("XMSS-style (h={height}, {} sigs)", 1u32 << height),
        pk_bytes: 32,
        sig_bytes,
        keygen_ms,
        sign_ms,
        verify_ms,
        verify_peak_kib: (sig_bytes + 64) as f64 / 1024.0,
    }
}

fn main() {
    let rows = vec![bench_wots(200), bench_xmss(10, 200), bench_xmss(12, 50)];

    println!("# pq-bench results (RFC-003)\n");
    println!("| Scheme | PK (B) | Sig (B) | Keygen (ms) | Sign (ms) | Verify (ms) | Verify x1000 (ms) | Verify peak (KiB) |");
    println!("|---|---:|---:|---:|---:|---:|---:|---:|");
    for r in &rows {
        println!(
            "| {} | {} | {} | {:.2} | {:.3} | {:.3} | {:.1} | {:.2} |",
            r.scheme, r.pk_bytes, r.sig_bytes, r.keygen_ms, r.sign_ms, r.verify_ms,
            r.verify_ms * 1000.0, r.verify_peak_kib
        );
    }
    println!("\n```json");
    println!("[");
    for (i, r) in rows.iter().enumerate() {
        println!(
            "  {{\"scheme\": {:?}, \"pk_bytes\": {}, \"sig_bytes\": {}, \"keygen_ms\": {:.3}, \"sign_ms\": {:.4}, \"verify_ms\": {:.4}, \"verify_1000_ms\": {:.2}, \"verify_peak_kib\": {:.3}}}{}",
            r.scheme, r.pk_bytes, r.sig_bytes, r.keygen_ms, r.sign_ms, r.verify_ms,
            r.verify_ms * 1000.0, r.verify_peak_kib,
            if i + 1 < rows.len() { "," } else { "" }
        );
    }
    println!("]");
    println!("```");
}
