#! /bin/sh

RUST_ROOT=lib
RUST_LIB_PATH=$RUST_ROOT/target/debug/deps/

CURRENT_DIR=$(pwd)
cd $RUST_ROOT
cargo build
cd $CURRENT_DIR

if [ ! -d ./build ]; then
    mkdir ./build
fi

gcc main.c -o build/main -L $RUST_LIB_PATH -l rust_in_c

# Append library path to the list
export LD_LIBRARY_PATH=$RUST_LIB_PATH:$LD_LIBRARY_PATH