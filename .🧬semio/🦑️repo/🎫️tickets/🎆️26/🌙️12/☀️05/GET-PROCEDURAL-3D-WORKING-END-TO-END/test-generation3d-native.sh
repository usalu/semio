#!/bin/bash
# 🧪️ Runs the tests of every generation3d workspace member one package at a time with the pinned toolchain, bypassing the repo compiler ingress.
# Peak memory stays one crate's build; passed packages are recorded in $OUT/passed.txt and skipped on the next run, failures go to $OUT/failed.txt.
set -u
ROOT="$(cd "$(dirname "$0")/../../../../../../.." && pwd)"
W="$ROOT/✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d"
TC="$HOME/.rustup/toolchains/$(sed -n 's/^channel *= *"\(.*\)"/\1/p' "$ROOT/rust-toolchain.toml")-aarch64-apple-darwin/bin"
OUT="${1:-/Volumes/SemioProcCS/agentA}"
mkdir -p "$OUT"; touch "$OUT/passed.txt"; : > "$OUT/failed.txt"
cd "$W" || exit 1
export CARGO_HOME="$OUT/cargo-home" RUSTC="$TC/rustc" RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$OUT/target" CARGO_BUILD_BUILD_DIR="$OUT/build"
"$TC/cargo" fetch --locked > /dev/null || exit 1
"$TC/cargo" metadata --offline --no-deps --format-version 1 | python3 -c 'import json,sys;[print(p["name"]+"\t"+p["manifest_path"]) for p in json.load(sys.stdin)["packages"]]' | sort -u > "$OUT/packages.tsv"
total=$(wc -l < "$OUT/packages.tsv"); index=0
while IFS=$'\t' read -r name manifest; do
 index=$((index+1))
 grep -qx "$name" "$OUT/passed.txt" && continue
 [ -n "${EXCLUDE:-}" ] && echo "$name" | grep -qxE "$EXCLUDE" && continue
 echo "=== [$index/$total] $name"
 if nice "$TC/cargo" test --offline -j "${JOBS:-2}" --no-fail-fast --manifest-path "$manifest" < /dev/null; then echo "$name" >> "$OUT/passed.txt"; else echo "$name" >> "$OUT/failed.txt"; fi
done < "$OUT/packages.tsv"
echo "=== passed $(wc -l < "$OUT/passed.txt") failed $(wc -l < "$OUT/failed.txt") of $total"
[ ! -s "$OUT/failed.txt" ]
