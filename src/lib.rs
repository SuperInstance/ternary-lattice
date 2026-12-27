//! # ternary-lattice
//!
//! Linear algebra over Z₃ = {-1, 0, +1}: vector add, inner product,
//! matrix multiply, seeded ternary vectors, and a noiseless
//! LWE-shaped sample for teaching. Not cryptography — see README.
//!
//! ```
//! use ternary_lattice::{hamming_weight, inner_product, lwe_sample, vec_add};
//!
//! // ℤ₃ vector arithmetic
//! let a = vec![1, -1, 0, 1];
//! let b = vec![0, 1, 1, -1];
//! let sum = vec_add(&a, &b);
//! assert_eq!(sum, vec![1, 0, 1, 0]);
//!
//! // Inner product in ℤ₃
//! let dot = inner_product(&a, &b);
//! assert_eq!(dot, 1);
//!
//! // LWE sampling (demonstration only — not secure!)
//! let secret = vec![1, -1, 0, 1, -1];
//! let (sample_a, sample_b) = lwe_sample(&secret, 42);
//! assert_eq!(sample_a.len(), secret.len());
//! // Noiseless LWE invariant: b = ⟨a, s⟩.
//! assert_eq!(sample_b, inner_product(&sample_a, &secret));
//!
//! // Hamming weight
//! assert_eq!(hamming_weight(&secret), 4);
//! ```

#![forbid(unsafe_code)]
/// Addition in ℤ₃ = {-1, 0, +1} (mod 3 in the signed-centred representation).
fn tadd(a: i8, b: i8) -> i8 {
    debug_assert!(
        (-1..=1).contains(&a) && (-1..=1).contains(&b),
        "ternary values must be in {{-1, 0, 1}}"
    );
    match (a, b) {
        (-1, -1) => 1,
        (-1, 0) => -1,
        (-1, 1) => 0,
        (0, -1) => -1,
        (0, 0) => 0,
        (0, 1) => 1,
        (1, -1) => 0,
        (1, 0) => 1,
        (1, 1) => -1,
        _ => 0,
    }
}

/// Multiplication in ℤ₃ = {-1, 0, +1}.
fn tmul(a: i8, b: i8) -> i8 {
    debug_assert!(
        (-1..=1).contains(&a) && (-1..=1).contains(&b),
        "ternary values must be in {{-1, 0, 1}}"
    );
    match (a, b) {
        (-1, -1) => 1,
        (-1, 1) => -1,
        (1, -1) => -1,
        (1, 1) => 1,
        _ => 0,
    }
}

/// Ternary vector addition (Z₃).
pub fn vec_add(a: &[i8], b: &[i8]) -> Vec<i8> {
    a.iter().zip(b).map(|(&x, &y)| tadd(x, y)).collect()
}

/// Ternary inner product (Z₃).
pub fn inner_product(a: &[i8], b: &[i8]) -> i8 {
    a.iter()
        .zip(b)
        .fold(0, |acc, (&x, &y)| tadd(acc, tmul(x, y)))
}

/// Ternary matrix-vector multiply.
pub fn mat_vec_mul(mat: &[Vec<i8>], vec: &[i8]) -> Vec<i8> {
    mat.iter().map(|row| inner_product(row, vec)).collect()
}

/// Ternary matrix multiply.
pub fn mat_mul(a: &[Vec<i8>], b: &[Vec<i8>]) -> Vec<Vec<i8>> {
    let cols = b.first().map(|r| r.len()).unwrap_or(0);
    (0..a.len())
        .map(|i| {
            (0..cols)
                .map(|j| {
                    let sum: i8 = (0..b.len()).fold(0, |acc, k| tadd(acc, tmul(a[i][k], b[k][j])));
                    sum
                })
                .collect()
        })
        .collect()
}

/// Generate a random ternary vector.
pub fn random_vec(len: usize, seed: u64) -> Vec<i8> {
    let mut s = seed;
    (0..len)
        .map(|i| {
            s = s
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            match (s.wrapping_add(i as u64)) % 3 {
                0 => -1,
                1 => 0,
                _ => 1,
            }
        })
        .collect()
}

/// Ternary LWE-style sample: (a, b = a·s + e) where s is secret, e is error.
pub fn lwe_sample(secret: &[i8], seed: u64) -> (Vec<i8>, i8) {
    let a = random_vec(secret.len(), seed);
    let b = inner_product(&a, secret);
    (a, b)
}

/// Norm: count of non-zero entries (Hamming weight).
pub fn hamming_weight(v: &[i8]) -> usize {
    v.iter().filter(|&&x| x != 0).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vec_add() {
        // Element-wise ℤ₃ addition: tadd(1,-1)=0, tadd(-1,1)=0, tadd(0,0)=0
        assert_eq!(vec_add(&[1, -1, 0], &[-1, 1, 0]), vec![0, 0, 0]);
    }

    #[test]
    fn test_vec_add_identity() {
        assert_eq!(vec_add(&[1, -1, 0], &[0, 0, 0]), vec![1, -1, 0]);
    }

    #[test]
    fn test_vec_add_wraps() {
        // 1 + 1 wraps to -1 in ℤ₃ (since 2 ≡ -1).
        assert_eq!(vec_add(&[1, 1], &[1, 1]), vec![-1, -1]);
    }

    #[test]
    fn test_vec_add_mismatched_length() {
        // zip stops at the shorter slice, so only the common prefix is added.
        assert_eq!(vec_add(&[1, 1, 1], &[1]), vec![-1]);
    }

    #[test]
    fn test_inner_product() {
        // tmul(1,1) = 1; tadd(1, 1) = -1 in ℤ₃.
        assert_eq!(inner_product(&[1, 1], &[1, 1]), -1);
    }

    #[test]
    fn test_inner_product_orthogonal() {
        // Disjoint supports have zero inner product.
        assert_eq!(inner_product(&[1, 0], &[0, 1]), 0);
    }

    #[test]
    fn test_inner_product_symmetry() {
        // ⟨a, b⟩ = ⟨b, a⟩.
        let a = [1, -1, 0, 1];
        let b = [-1, 0, 1, 1];
        assert_eq!(inner_product(&a, &b), inner_product(&b, &a));
    }

    #[test]
    fn test_mat_vec_mul() {
        let mat = vec![vec![1, 0], vec![0, 1]]; // identity
        let v = vec![1, -1];
        assert_eq!(mat_vec_mul(&mat, &v), vec![1, -1]);
    }

    #[test]
    fn test_mat_vec_mul_non_identity() {
        // [[1,1],[0,1]] · [1,-1] = [tadd(tmul(1,1),tmul(1,-1)), tadd(tmul(0,1),tmul(1,-1))]
        //                       = [tadd(1,-1), tadd(0,-1)] = [0, -1]
        let mat = vec![vec![1, 1], vec![0, 1]];
        assert_eq!(mat_vec_mul(&mat, &[1, -1]), vec![0, -1]);
    }

    #[test]
    fn test_mat_mul_identity() {
        let id = vec![vec![1, 0], vec![0, 1]];
        assert_eq!(mat_mul(&id, &id), id);
    }

    #[test]
    fn test_mat_mul_non_trivial() {
        // A = [[1,1],[0,1]], B = [[1,0],[1,1]]
        // c00 = tadd(tmul(1,1), tmul(1,1)) = tadd(1,1) = -1
        // c01 = tadd(tmul(1,0), tmul(1,1)) = tadd(0,1) = 1
        // c10 = tadd(tmul(0,1), tmul(1,1)) = tadd(0,1) = 1
        // c11 = tadd(tmul(0,0), tmul(1,1)) = tadd(0,1) = 1
        let a = vec![vec![1, 1], vec![0, 1]];
        let b = vec![vec![1, 0], vec![1, 1]];
        assert_eq!(mat_mul(&a, &b), vec![vec![-1, 1], vec![1, 1]]);
    }

    #[test]
    fn test_mat_mul_empty() {
        let empty: Vec<Vec<i8>> = vec![];
        assert_eq!(mat_mul(&empty, &empty), Vec::<Vec<i8>>::new());
    }

    #[test]
    fn test_random_vec() {
        let v = random_vec(10, 42);
        assert_eq!(v.len(), 10);
        assert!(v.iter().all(|&x| (-1..=1).contains(&x)));
    }

    #[test]
    fn test_random_vec_deterministic() {
        // Same seed reproduces the same vector.
        assert_eq!(random_vec(8, 7), random_vec(8, 7));
    }

    #[test]
    fn test_random_vec_empty() {
        assert!(random_vec(0, 42).is_empty());
    }

    #[test]
    fn test_lwe_sample() {
        let secret = vec![1, -1, 0, 1];
        let (a, b) = lwe_sample(&secret, 123);
        assert_eq!(a.len(), 4);
        // Noiseless LWE invariant: b = ⟨a, s⟩.
        assert_eq!(b, inner_product(&a, &secret));
    }

    #[test]
    fn test_hamming_weight() {
        assert_eq!(hamming_weight(&[1, -1, 0, 0, 1]), 3);
        assert_eq!(hamming_weight(&[0, 0, 0]), 0);
        assert_eq!(hamming_weight(&[]), 0);
    }
}
