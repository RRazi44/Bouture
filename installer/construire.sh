#!/bin/sh
# Construit dist/Bouture-Setup.exe (Rust, mingw-w64 et NSIS requis).
set -eu
cd "$(dirname "$0")/.."
mkdir -p dist
cargo build --release --locked --target x86_64-pc-windows-gnu
makensis -V2 -WX installer/bouture.nsi
sha256sum dist/Bouture-Setup.exe
