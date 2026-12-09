import Mersenne31

open Mersenne31

def cases : List (Nat × Nat) :=
  [(0, 0), (1, 2), (p - 1, 1), (p - 1, p - 1), (123456789, 987654321),
   (2 ^ 30, 2 ^ 30), (2147483646, 2147483646), (1000003, 999999937)]

def main : IO Unit := do
  IO.println "{"
  IO.println "  \"field\": \"Mersenne31\","
  IO.println s!"  \"p\": {p},"
  IO.println "  \"vectors\": ["
  let mut first := true
  for (a, b) in cases do
    if !first then IO.println ","
    first := false
    IO.print s!"    \{\"a\": {a}, \"b\": {b}, \"add\": {add a b}, \"sub\": {sub a b}, \"mul\": {mul a b}, \"fast_reduce_mul\": {fastReduceMod (a * b)}}"
  IO.println ""
  IO.println "  ]"
  IO.println "}"
