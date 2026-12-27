# ternary-lattice

Linear algebra over the field **Z3** — vectors and matrices whose
entries are {-1, 0, +1}, with addition and multiplication mod 3 — plus
a seeded ternary vector generator and a *noiseless* LWE-shaped sample
generator for teaching. Despite the name and the LWE vocabulary, this
crate is **not cryptography**: it has no error distribution, no
security parameter, no packing, and no constant-time guarantees, and
nothing in it should be used to protect data.

## Install

```toml
[dependencies]
ternary-lattice = "0.1.4"
```

[docs.rs](https://docs.rs/ternary-lattice) ·
[source](https://github.com/SuperInstance/ternary-lattice) ·
[CHANGELOG](CHANGELOG.md)

## Thesis

Z3 is the smallest field in which -1, 0 and +1 are three distinct
elements, and it is the natural arithmetic for balanced-ternary data:
`+1 + +1 = -1 (mod 3)`, negation is a sign flip, and zero absorbs
multiplication. This crate is the plain, readable implementation of
that arithmetic for `i8` slices — the version you read to check your
understanding, and the baseline faster packed implementations (see
`ternary-types`, `ternary-matrix`) are measured against. Its value is
correctness you can see, not speed or secrecy.

## Theory, as implemented

Addition and multiplication tables (signed-centred representatives):

| + | -1 | 0 | +1 |   | x | -1 | 0 | +1 |
|---|----|---|----|---|---|----|---|----|
| **-1** | +1 | -1 | 0 |   | **-1** | +1 | 0 | -1 |
| **0** | -1 | 0 | +1 |   | **0** | 0 | 0 | 0 |
| **+1** | 0 | +1 | -1 |   | **+1** | -1 | 0 | +1 |

`vec_add` is element-wise addition; `inner_product` is
`sum_i a_i * b_i` reduced in Z3 — a bilinear form: symmetric, linear
in each argument, and non-degenerate (if `<a, b> = 0` for all `b`,
then `a = 0`). `mat_vec_mul` and `mat_mul` are the ordinary matrix
products with Z3 arithmetic in place of integer arithmetic.
`hamming_weight` counts non-zero entries — the L0 "norm", relevant
when a secret is sparse, since sparse secrets are easier to search.

**On LWE.** Learning With Errors (Regev 2005) asks for a secret `s`
given samples `(a, <a, s> + e)` where the error `e` is drawn from a
narrow distribution over a large modulus `q`. The error is the entire
source of hardness. `lwe_sample` here sets `e = 0` over Z3, so each
sample is one exact linear equation in `s`: `n` samples with linearly
independent `a` determine an `n`-entry secret by Gaussian elimination
over Z3. It demonstrates the *shape* of an LWE sample and nothing
more. Real schemes (e.g. Kyber/ML-KEM) use moduli in the thousands,
ring structure, and carefully sampled errors; none of that is here,
and earlier versions of this README claiming post-quantum or
key-size advantages for this code were wrong and have been removed.

**Random vectors.** `random_vec(len, seed)` is a 64-bit LCG
(Knuth's MMIX constants) reduced mod 3. It is deterministic — same
seed, same vector — which is what you want in tests and examples. It
is not a CSPRNG, and the mod-3 reduction of an LCG is not perfectly
uniform; do not use it for keys, nonces, or sampling that needs
statistical quality.

## Worked example (measured)

`cargo run --example worked_example` prints:

```text
vec_add=[1, 0, 1, 0]
inner_product=1
mat_mul=[[-1, 1], [1, 1]]
random_vec(10,42)=[1, -1, 0, 0, -1, 0, 1, 0, 0, 0]
lwe a=[1, -1, 0, 0, -1] b=0 <a,s>=0 weight(s)=4
```

Check `inner_product` by hand for `a = [1,-1,0,1]`, `b = [0,1,1,-1]`:
products are `0, -1, 0, -1`, summing to `-2`, and `-2 mod 3 = +1`.
The last line asserts the noiseless invariant `b = <a, s>` exactly —
the property that makes the sample useless as encryption.

## Complexity

| Operation | Time | Extra space |
|---|---|---|
| `vec_add` | O(n) | O(n) |
| `inner_product` | O(n) | O(1) |
| `mat_vec_mul` (m x n) | O(mn) | O(m) |
| `mat_mul` (m x n by n x p) | O(mnp) | O(mp) |
| `random_vec`, `lwe_sample` | O(n) | O(n) |
| `hamming_weight` | O(n) | O(1) |

Entries are one `i8` each; there is no bit-packing in this crate
(2 bits per trit is available in `ternary-types::PackedTrits`).

## API guide

| Function | Behaviour |
|---|---|
| `vec_add(a, b) -> Vec<i8>` | Element-wise Z3 addition; stops at the shorter slice |
| `inner_product(a, b) -> i8` | Z3 dot product; stops at the shorter slice |
| `mat_vec_mul(m, v) -> Vec<i8>` | One inner product per row |
| `mat_mul(a, b) -> Vec<Vec<i8>>` | Matrix product; see shape caveat below |
| `random_vec(len, seed) -> Vec<i8>` | Deterministic LCG trits |
| `lwe_sample(secret, seed) -> (Vec<i8>, i8)` | `(a, <a, secret>)`, no error term |
| `hamming_weight(v) -> usize` | Count of non-zero entries |

## Limitations

- **Not cryptography** (see Theory). No error term, no security
  parameter, LCG randomness, branching `match` arithmetic — not
  constant-time, whatever earlier README versions claimed.
- **Inputs are not validated in release builds.** Entries outside
  {-1, 0, +1} hit a `debug_assert!` in debug builds and silently
  produce 0-ish results in release. Validate at your boundary, or use
  the `Ternary` enum from `ternary-types`, which cannot hold an
  invalid value.
- **Length mismatches truncate.** `vec_add` and `inner_product` zip,
  so extra entries in the longer slice are ignored rather than
  reported.
- **`mat_mul` assumes well-formed shapes.** It indexes `a[i][k]` and
  `b[k][j]` directly; ragged rows or an inner-dimension mismatch
  panic with an index error instead of returning a typed error.
- Matrices are `Vec<Vec<i8>>` — allocation-heavy and cache-unfriendly
  by design; this is the readable baseline, not the fast path.

## Related crates

- [`ternary-types`](https://crates.io/crates/ternary-types) — the
  `Ternary` enum, `TritVector`, `TernaryMatrix`, 2-bit packing.
- [`ternary-matrix`](https://crates.io/crates/ternary-matrix) —
  matrix operations over ternary values.
- [`ternary-tensor`](https://crates.io/crates/ternary-tensor) —
  multi-dimensional ternary arrays.

## References

1. Regev, O. (2005). "On Lattices, Learning with Errors, Random
   Linear Codes, and Cryptography." *STOC '05*, 84–93.
2. Micciancio, D., Regev, O. (2009). "Lattice-based Cryptography."
   In *Post-Quantum Cryptography*, Springer, 147–191.
3. Knuth, D. E. (1997). *The Art of Computer Programming, Vol. 2*,
   3rd ed., §3.2.1 (linear congruential generators) and §4.1
   (balanced ternary).

## License

MIT (see [LICENSE](LICENSE)).
