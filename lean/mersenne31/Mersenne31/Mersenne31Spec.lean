/- Mersenne31 field arithmetic specification (p = 2^31 - 1).
   Definitions only; proofs live in `Mersenne31Proofs.lean`. -/
namespace Mersenne31

/-- The Mersenne prime p = 2^31 - 1. -/
def p : Nat := 2 ^ 31 - 1

def add (a b : Nat) : Nat := (a + b) % p

/-- Subtraction representative in [0, p): a - b (mod p). -/
def sub (a b : Nat) : Nat := (a + p - b % p) % p

def mul (a b : Nat) : Nat := (a * b) % p

/-- One fast Mersenne reduction step: (x & p) + (x >> 31).
    Since 2^31 ≡ 1 (mod p), this preserves the residue mod p. -/
def fastReduce (x : Nat) : Nat := (x &&& p) + (x >>> 31)

/-- Fast reduction followed by a final mod, equal to `x % p` (proved). -/
def fastReduceMod (x : Nat) : Nat := fastReduce x % p

end Mersenne31
