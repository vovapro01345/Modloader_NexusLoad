#!/bin/sh
set -e
cd "$(dirname "$0")"
cargo build --release
cp target/release/libnexusload.so ../dist/MinecraftRust/libraries/
cp target/release/libexample_mod.so ../dist/MinecraftRust/mods/
