#!/bin/sh
set -e
cargo build -p kernel --target x86_64-unknown-none
cargo run -p builder -- target/x86_64-unknown-none/debug/kernel
qemu-system-x86_64 \
 -drive format=raw,file=target/x86_64-unknown-none/debug/os-bios.img \
 -drive format=raw,file=disk.img,if=ide,index=1 \
 -serial stdio -m 256M
