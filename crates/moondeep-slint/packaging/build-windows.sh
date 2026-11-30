#!/usr/bin/env bash
# build-windows.sh — cross-compile MoonDeep for Windows (x86_64)
# from this Linux host and package it the way the festival slice
# ships: a zip holding the game exe and a README.
#
# Route (surveyed 2026-11-27; record:
# ~/workspace/moondeep-festival-20261127/PHASE1-WINDOWS.md):
# Rust target x86_64-pc-windows-gnu, linked by the system
# mingw-w64 gcc. The MSVC target cannot be linked from a Linux
# host (it needs the Microsoft linker and the Windows SDK); the
# gnullvm target needs an LLVM-MinGW toolchain and is unproven
# against this dependency set. The GNU target's std component is
# installed for primo's default (stable) rustup toolchain, and
# the Slint winit/femtovg stack is pure Rust over pre-generated
# windows-sys bindings, so nothing in the tree needs a Windows
# machine to build.
#
# Contract:
#   in : this crate; a Rust toolchain carrying the
#        x86_64-pc-windows-gnu std component; mingw-w64-gcc on
#        PATH; zip.
#   out: packaging/moondeep-windows.zip (+ .sha256) containing
#        MoonDeep.exe and README.txt. The game's art is embedded
#        in the binary by Slint at compile time; no data files
#        ride along.
# Every step fails the script on error; nothing is half-packaged.
set -euo pipefail

cd "$(dirname "$0")/.."

TARGET=x86_64-pc-windows-gnu
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
export CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc
export CXX_x86_64_pc_windows_gnu=x86_64-w64-mingw32-g++
export AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar

cargo build --release --target "$TARGET" --bin moondeep-slint

WORK=packaging/.windows-work
rm -rf "$WORK"
mkdir -p "$WORK"
cp "target/$TARGET/release/moondeep-slint.exe" "$WORK/MoonDeep.exe"
cp packaging/README-windows.txt "$WORK/README.txt"
rm -f packaging/moondeep-windows.zip
( cd "$WORK" && zip -q ../moondeep-windows.zip MoonDeep.exe README.txt )
sha256sum packaging/moondeep-windows.zip > packaging/moondeep-windows.zip.sha256
rm -rf "$WORK"
echo "built: packaging/moondeep-windows.zip"
