#! /bin/sh

export LD_LIBRARY_PATH=target/debug/deps/:$LD_LIBRARY_PATH
./build/main
