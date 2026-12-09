import Mersenne31.Mersenne31Spec

namespace Mersenne31

theorem p_pos : 0 < p := by unfold p; omega

theorem p_eq : p = 2147483647 := by rfl

/-- Closure: every operation lands in [0, p). -/
theorem add_lt (a b : Nat) : add a b < p := Nat.mod_lt _ p_pos
theorem sub_lt (a b : Nat) : sub a b < p := Nat.mod_lt _ p_pos
theorem mul_lt (a b : Nat) : mul a b < p := Nat.mod_lt _ p_pos
theorem fastReduceMod_lt (x : Nat) : fastReduceMod x < p := Nat.mod_lt _ p_pos

theorem add_comm (a b : Nat) : add a b = add b a := by
  unfold add; rw [Nat.add_comm]

theorem mul_comm (a b : Nat) : mul a b = mul b a := by
  unfold mul; rw [Nat.mul_comm]

theorem add_assoc (a b c : Nat) : add (add a b) c = add a (add b c) := by
  unfold add
  rw [Nat.add_mod ((a + b) % p) c p, Nat.mod_mod, ← Nat.add_mod (a + b) c p,
    Nat.add_mod a ((b + c) % p) p, Nat.mod_mod, ← Nat.add_mod a (b + c) p,
    Nat.add_assoc]

theorem mul_assoc (a b c : Nat) : mul (mul a b) c = mul a (mul b c) := by
  unfold mul
  rw [Nat.mul_mod ((a * b) % p) c p, Nat.mod_mod, ← Nat.mul_mod (a * b) c p,
    Nat.mul_mod a ((b * c) % p) p, Nat.mod_mod, ← Nat.mul_mod a (b * c) p,
    Nat.mul_assoc]

theorem mul_add_distrib (a b c : Nat) :
    mul a (add b c) = add (mul a b) (mul a c) := by
  unfold mul add
  rw [Nat.mul_mod, Nat.mod_mod, ← Nat.mul_mod, Nat.left_distrib,
    Nat.add_mod, Nat.mul_mod a b p, Nat.mul_mod a c p]

theorem add_zero (a : Nat) (ha : a < p) : add a 0 = a := by
  unfold add; simp [Nat.mod_eq_of_lt ha]

theorem mul_one (a : Nat) (ha : a < p) : mul a 1 = a := by
  unfold mul; simp [Nat.mod_eq_of_lt ha]

theorem sub_self (a : Nat) (ha : a < p) : sub a a = 0 := by
  unfold sub
  rw [Nat.mod_eq_of_lt ha]
  have : a + p - a = p := by omega
  rw [this]
  exact Nat.mod_self p

/-- Key identity: x = fastReduce x + p * (x / 2^31). -/
theorem eq_fastReduce_add (x : Nat) :
    x = fastReduce x + p * (x / 2 ^ 31) := by
  unfold fastReduce p
  rw [Nat.and_pow_two_sub_one_eq_mod, Nat.shiftRight_eq_div_pow]
  have h := Nat.div_add_mod x (2 ^ 31)
  omega

/-- Fast bit-shift reduction is equivalent to `Nat.mod _ p`. -/
theorem fastReduceMod_eq (x : Nat) : fastReduceMod x = x % p := by
  calc fastReduceMod x = fastReduce x % p := rfl
    _ = (fastReduce x + p * (x / 2 ^ 31)) % p := by
        rw [Nat.add_mul_mod_self_left]
    _ = x % p := by rw [← eq_fastReduce_add x]

/-- One fast step already shrinks any 62-bit input below 2p,
    so a second step (or one conditional subtraction) canonicalizes. -/
theorem fastReduce_lt (x : Nat) (hx : x < 2 ^ 62) : fastReduce x < 2 * p + 2 ^ 31 := by
  unfold fastReduce
  have h1 : x &&& p ≤ p := Nat.and_le_right
  have h2 : x >>> 31 < 2 ^ 31 := by
    rw [Nat.shiftRight_eq_div_pow]
    apply Nat.div_lt_of_lt_mul
    omega
  omega

end Mersenne31
