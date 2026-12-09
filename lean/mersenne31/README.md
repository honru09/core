# Mersenne31 field arithmetic (Lean 4)

Formalization of Mersenne31 (`p = 2^31 - 1`) field arithmetic for issue #12
(Option A), following the repo Spec/Proofs separation:

- `Mersenne31/Mersenne31Spec.lean` — definitions: `p`, `add`, `sub`, `mul`,
  `fastReduce` (`(x &&& p) + (x >>> 31)`), `fastReduceMod`.
- `Mersenne31/Mersenne31Proofs.lean` — closure in `[0, p)`, commutativity,
  associativity, distributivity, `sub_self`, and the key equivalence
  `fastReduceMod_eq : fastReduceMod x = x % p` (via
  `x = fastReduce x + p * (x / 2^31)`), plus a one-step bound for 62-bit inputs.

Zero `sorry`, zero custom axioms; transitive axioms are within
`{propext, Classical.choice, Quot.sound}` (check with `lake exe axioms`).

```bash
cd lean/mersenne31
lake build
lake exe axioms
lake exe export-vectors   # deterministic Lean -> Rust JSON test vectors
```

Committed vectors: `vectors.json` (regenerate with the command above;
values cross-checked against independent modular arithmetic).

Note: `.github/workflows/ci-gates.yml` is G1 Spec-Locked, so this PR does not
edit it; adding `lean/mersenne31` to the G2 package list needs a maintainer
change or the `spec-lock-approved` label.
