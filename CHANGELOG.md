# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.4] - 2026-12-27

### Documentation

- README rewritten and corrected: removed post-quantum, key-size and
  constant-time claims the code does not support; `lwe_sample` is
  documented as noiseless (exact linear equation, not encryption) and
  `random_vec` as a deterministic LCG. Added limitations (unvalidated
  inputs, truncating zips, `mat_mul` shape panics), a measured worked
  example (`examples/worked_example.rs`), and crate metadata.
  No API or behaviour changes.

## [0.1.3] - 2026-12-25

### Documentation

- README: install instructions, the latest version, and a version history.

## [0.1.2] - 2026-12-25

### Changed
- The crate is licensed under MIT instead of Apache-2.0, matching the rest of the fleet.
- The public functions carry documentation, and the crate documentation carries a worked example.
- The package no longer ships `lib.rs` at its top level. It was never compiled - the crate root is `src/lib.rs` -
  and it held a second, older copy of the lattice code.

### Compatibility
- The public API is unchanged: the same seven functions are exported. `cargo semver-checks` against 0.1.1 reports
  that no version bump is required beyond this one: 208 checks pass.

[0.1.2]: https://github.com/SuperInstance/ternary-lattice/compare/v0.1.1...v0.1.2
