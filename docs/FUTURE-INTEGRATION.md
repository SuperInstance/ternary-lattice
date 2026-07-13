# Future Integration: ternary-lattice

> **Status: aspirational / not yet implemented.** This document describes
> *proposed* integration directions. The APIs named below — `TernaryLattice`
> (meet/join semilattice), `LatticeMap`, `LatticeMorphism`, and `no_std`
> support — **do not exist in the current crate** and are tracked here as
> design notes only.
>
> What the crate actually ships today is the ℤ₃ cryptographic substrate in
> `src/lib.rs`: `vec_add`, `inner_product`, `mat_vec_mul`, `mat_mul`,
> `random_vec`, `lwe_sample`, and `hamming_weight` (see the README). It is
> `std`-dependent and exposes no `meet`/`join`/`LatticeMap`/`LatticeMorphism`
> types. Treat everything below as a wishlist, not a supported API.

## Current State
The shipped crate provides ℤ₃ arithmetic primitives for ternary values {-1, 0, +1}: vector add, inner product, matrix-vector and matrix-matrix multiply, a seeded PRNG, noiseless LWE sample generation, and Hamming weight (see `src/lib.rs` and the README). It is **not** `no_std`, and does **not** yet provide partial orders, semilattice (meet/join) operations, lattice maps, or lattice morphisms — those are the proposed additions discussed below.

## Integration Opportunities

### With ternary-cell (Room Hierarchies)
Every `CellGrid` in ternary-cell forms a spatial lattice. ternary-lattice's `TernaryLattice` meet/join operations can define how room states merge when cells synchronize. A `LatticeMap<Ternary, CellState>` maps directly to the room's tile store — keys are cell coordinates, values are ternary-encoded states. The information ordering (0 = unknown/bottom, ±1 = concrete) matches ternary-cell's predict→perceive cycle: predictions start at Zero (unknown) and resolve to Neg/Pos during perception.

### With construct-core (Capability Ordering)
construct-core's `SkillSpec` capabilities form a lattice — some skills subsume others. `LatticeMorphism` can express capability refinement: a Layer 2 async skill morphs into a Layer 1 sync skill (information loss). The partial order becomes a skill dependency graph where `meet` = shared capability subset, `join` = combined capability superset.

### With ternary-diff (Structured Merge)
ternary-diff's three-way merge needs a semilattice for conflict resolution. `TernaryLattice::join(a, b)` provides a deterministic merge when both branches modified the same cell — the join selects the "most informative" value, preferring concrete (±1) over unknown (0).

## Potential in Mature Systems
In room-as-codespace, each room has a lattice position. PLATO's room registry becomes a lattice where rooms are partially ordered by capability — a "sensor processing" room subsumes a "basic monitoring" room. Agent navigation through rooms follows lattice paths: you can only move "up" (more capable) or "down" (more restricted). The ESP32 runs a single-element lattice (bottom); the DGX runs the top element.

## Cross-Pollination Ideas
- **ternary-topology**: Lattice structure defines the topology of the strategy space. Peaks/valleys in the fitness landscape correspond to join-irreducible elements.
- **ternary-fuzzy**: Fuzzy membership degrees (Low/Medium/High) form a lattice. Fuzzy inference rules become lattice morphisms preserving ordering.
- **Music theory (flux-algebra)**: Tonal gravity is a lattice — tension moves toward resolution. The PLR group operations are lattice automorphisms.

## Dependencies for Next Steps
- Define `RoomLattice` trait mapping room IDs to lattice positions in construct-core
- Add `LatticeMap` serialization for ternary-protocol wire format
- Implement `LatticeMorphism` for skill capability refinement across construct-core layers
- Benchmark lattice operations on ESP32 to verify `no_std` performance targets
