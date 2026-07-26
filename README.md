# Const range validation by derive

This is a stable-Rust facsimile of the C++ static-reflection example:

- `#[range(...)]` is the field annotation.
- `#[derive(RangeValidate)]` performs the compile-time field traversal.
- The generated `Config::validate` is a `const fn`, so its result can be
  asserted during compilation.
- Bounds are inclusive.
- Fields without a `range` annotation are ignored.
- If a field has several `range` annotations, all of them must hold.

Rust does not currently have C++-style static reflection, and stable Rust
cannot call a trait method through a generic `const fn`. A derive macro
therefore performs the reflection step and emits an inherent `const fn` for
the annotated type.

Run the example with:

```sh
cargo run -p demo
```

The example checks one valid and one invalid configuration both at compile
time and at runtime.
