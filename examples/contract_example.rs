// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use ternary_lattice::{inner_product, vec_add};
    let a = vec![1, -1, 0, 1];
    let b = vec![0, 1, 1, -1];
    assert_eq!(vec_add(&a, &b), vec![1, 0, 1, 0]);
    assert_eq!(inner_product(&a, &b), 1);
}
