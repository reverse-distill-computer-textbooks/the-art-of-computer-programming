# Python and Rust labs

Run the same original small examples in both languages. They illustrate correctness and cost models; they are not timing measurements.

- [Volumes 1 and 3](./vol13/README.md): Euclidean traces, arena tree traversal, stable merge and inversions, searching.
- [Volume 2 source in Python](./vol2/lab.py) and [Rust](./vol2/rust/src/main.rs): deterministic LCG cycle enumeration, unbiased residue mapping, Fisher–Yates choice paths, limb multiplication, Bézout coefficients, Horner’s rule, and truncated power-series inversion.
- [Volume 4](./vol4/README.md): Gray order, combinations, exact cover, SAT and graph coloring.

From the repository root, Python 3.10+ and Rust 1.85+:

```sh
python3 labs/vol2/lab.py
cargo run --quiet --locked --manifest-path labs/vol2/rust/Cargo.toml
python3 -m unittest discover -s tests -v
cargo test --locked --manifest-path labs/vol2/rust/Cargo.toml
```

Append `random` or `arithmetic` to either Volume 2 demo command to run just that chapter. Series inversion works in the coefficient ring modulo m for a series with constant coefficient 1. For arbitrary power-series coefficients see the conditions in Chapter 4. Representable signed arithmetic is required for the small Rust Bézout and Horner functions. The LCG deliberately has only sixteen states in the example. Do not use these random routines for security or production simulations.
