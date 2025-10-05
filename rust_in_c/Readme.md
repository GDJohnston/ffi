# Rust in C

This project links a Rust library into C code.
The Rust library can be found in the `lib` folder, it is built using cargo.
Cargo is instructed to compile a dynamic system library by adding the [cdylib] crate type attribute to the manifest file `Cargo.toml`.
The function in the `lib.rs` file is defined with the `no_mangle` and the `extern "C"` attributes, this makes rustc produce an ABI that can be linked to from C.
The Foreign Function Interface is defined in the `rust_bindings.h` file.

The make script triggers a cargo build instruction in the `lib` folder, then builds the C project with links to the rust library.
The run script exports the dynamic library path so it can be found by the C code and runs the C executable.

[cdylib]:https://doc.rust-lang.org/reference/linkage.html#r-link.cdylib
