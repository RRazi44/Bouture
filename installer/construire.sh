#!/bin/sh
# Construit dist/Bouture-Setup.exe (Rust, mingw-w64 et NSIS requis).
set -eu
cd "$(dirname "$0")/.."
mkdir -p dist
cargo build --release --locked --target x86_64-pc-windows-gnu
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
makensis -V2 -WX -DVERSION="$version" installer/bouture.nsi
sha256sum dist/Bouture-Setup.exe
