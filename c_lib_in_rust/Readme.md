# C Library in Rust

This project links a pre-built C library into a Rust project.
The build script `build.rs` passes the library folder and library name to cargo's linker, note the library name is not the same as the filename.
The library can be found in the `lib/hello_c` folder and can be linked to your Rust code by cargo.

The Foreign Function Interface is defined in the `main.rs` file.
The declaration and calling of any foreign functions must be wrapped in unsafe blocks as Rust can't make guarantees about them.

## The "Pre-Built" Library

Libraries are system dependent, meaning if I committed a library built for my machine, it won't necessarly work for everyone that clones the repo.
To get arround this, the source code for this library has been included so the user can build their own.
A script `make.sh` has been also been included demonstrating how I built my version of the library.
Running this script will work for most users with gcc installed, others will need to install gcc or convert the script to another build system.
Users need to take care to match the output location and file name of this script as it is depended on by the build script.
