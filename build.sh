#!/usr/bin/env sh
set -eu
cd "$(dirname "$0")"
cargo build --release --workspace
printf '\nNexusLoad build complete:\n'
printf '  target/release/libnexusload.so (Linux)\n'
printf '  target/release/libexample_mod.so (Linux)\n'
