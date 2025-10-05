# C Built from Rust

This project builds the C source code as a library and links it to the Rust program.
The C source code can be found in the `lib` folder.
The project uses the [cc] crate in the build script `build.rs` to compile the c code into a library.
The crate does this by calling the correct build system for you machine.
The built library can then be linked by cargo to your Rust code after it has been compiled.

The FFI module in the standard library crate, provides intermediates for sending and retrieving data from foreign functions.
The Foreign Function Interface is described in the `hello_bindings.rs` file.
The declaration and calling of any foreign functions must be wrapped in unsafe blocks as Rust can't make guarantees about them.

[cc]:https://crates.io/crates/cc/1.2.38
