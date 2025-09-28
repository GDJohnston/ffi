#! /bin/sh

export LD_LIBRARY_PATH=lib/target/debug/deps/:$LD_LIBRARY_PATH
./build/main
