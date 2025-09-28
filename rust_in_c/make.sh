#! /bin/sh

RUST_LIB_PATH=target/debug/deps/

cargo build

if [ ! -d ./build ]; then
    mkdir ./build
fi

gcc main.c -o build/main -L $RUST_LIB_PATH -l rust_in_c

# Append library path to the list
export LD_LIBRARY_PATH=$RUST_LIB_PATH:$LD_LIBRARY_PATH