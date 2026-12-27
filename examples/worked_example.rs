use ternary_lattice::{hamming_weight, inner_product, lwe_sample, mat_mul, random_vec, vec_add};

fn main() {
    let a = [1, -1, 0, 1];
    let b = [0, 1, 1, -1];
    println!("vec_add={:?}", vec_add(&a, &b));
    println!("inner_product={}", inner_product(&a, &b));
    let m = vec![vec![1, 1], vec![0, 1]];
    let n = vec![vec![1, 0], vec![1, 1]];
    println!("mat_mul={:?}", mat_mul(&m, &n));
    println!("random_vec(10,42)={:?}", random_vec(10, 42));
    // Noiseless sample: b is exactly <a,s>, so n such samples are a
    // linear system over Z3 that determines s. This is not encryption.
    let secret = [1, -1, 0, 1, -1];
    let (sample_a, sample_b) = lwe_sample(&secret, 42);
    println!(
        "lwe a={:?} b={} <a,s>={} weight(s)={}",
        sample_a,
        sample_b,
        inner_product(&sample_a, &secret),
        hamming_weight(&secret)
    );
    assert_eq!(sample_b, inner_product(&sample_a, &secret));
}
