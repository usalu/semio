#!/bin/bash
# usage: rust-suites.sh <log folder> — the course, server and proctor Rust suites one after the other (native toolchain, -j 2), then `proctor check` on the course
cd /Users/ueli/Documents/semio
TC=~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
export PATH="$TC:$PATH" RUSTC="$TC/rustc" RUSTC_WRAPPER= CARGO_TARGET_DIR=.cache/b/r/m/u/l/acd/n
out="$1"; mkdir -p "$out"
C=🧰️framework/🛍️products/📚️course/🧪️tests
for m in "$C/🥣️companion" "$C/🎞️companion-runs"; do "$TC/cargo" test -j 2 --manifest-path "$m/📦️packages/🦀️rust/Cargo.toml" > "$out/course-$(basename "$m").txt" 2>&1; echo "course $m exit $?" >> "$out/summary.txt"; done
"$TC/cargo" test -j 2 --manifest-path 🧰️framework/🛍️products/🖥️server/🧪️tests/🥣️companion/📦️packages/🦀️rust/Cargo.toml > "$out/server-tests.txt" 2>&1; echo "server-tests exit $?" >> "$out/summary.txt"
"$TC/cargo" test -j 2 --manifest-path 🎓️teaching/🛂️proctor/🔨️modules/🧠️domain/📦️packages/🦀️rust/Cargo.toml > "$out/proctor-domain.txt" 2>&1; echo "proctor-domain exit $?" >> "$out/summary.txt"
"$TC/cargo" test -j 2 --manifest-path 🎓️teaching/🛂️proctor/📦️packages/🦀️rust/Cargo.toml > "$out/teaching-proctor.txt" 2>&1; echo "teaching-proctor exit $?" >> "$out/summary.txt"
.cache/b/r/m/u/l/acd/n/debug/proctor check 🎓️teaching/🏛️architecture/📚️course/🔣️.json > "$out/check.txt" 2>&1; echo "proctor check exit $?" >> "$out/summary.txt"
