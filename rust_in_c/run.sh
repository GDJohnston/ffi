#! /bin/sh

# Append library path to the list
export LD_LIBRARY_PATH=lib/target/debug/deps/:$LD_LIBRARY_PATH

./build/main
