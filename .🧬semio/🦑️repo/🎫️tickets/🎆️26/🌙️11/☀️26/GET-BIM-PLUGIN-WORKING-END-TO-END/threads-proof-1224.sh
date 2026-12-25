#!/bin/sh
# Proof for blocker g1-m15-452: does rustc give the same bytes twice with -Z threads=0 and with -Z threads=1?
# Compiles semio-framework-value-clone-source and its whole closure twice each way for wasm32-wasip2 from ~/.frz/ccx
# and compares every rlib and rmeta. It calls cargo directly, not `repo cargo`: the unit cache is what is under test and
# would hand the first result back. Run it in the capacity ledger, from this folder:
#   repo capacity run --memory=<peak> -- sh threads-proof-1224.sh
# Writes only below $OUT (this ticket's generated folder, removed on exit).
# Exit 0: proof holds (0 differs, 1 does not). Exit 1: it does not. Exit 2: a build failed.
T=$(cd "$(dirname "$0")" && pwd)
SNAPSHOT="${SNAPSHOT:-$HOME/.frz/ccx}"
OUT="$T/🗑️generated/threads-proof"
CRATE="${CRATE:-semio-framework-value-clone-source}"
TOOLCHAIN="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
rm -rf "$OUT"; mkdir -p "$OUT" || exit 2
trap 'rm -rf "$OUT"; rmdir "$T/🗑️generated" 2>/dev/null' EXIT
trap 'exit 2' INT TERM
export CARGO_HOME="${CARGO_HOME:-$(cd "$T/../../../../../../.." && pwd)/.cache/b/r/m/cargo/home}"
cd "$SNAPSHOT" || exit 2

build() {
  rm -rf "$OUT/target"
  env PATH="$TOOLCHAIN:$PATH" RUSTC="$TOOLCHAIN/rustc" RUSTC_WRAPPER= CARGO_INCREMENTAL="${CARGO_INCREMENTAL:-0}" \
    RUSTFLAGS="-Z threads=$1 -Z share-generics=yes" \
    CARGO_TARGET_DIR="$OUT/target" CARGO_BUILD_BUILD_DIR="$OUT/target/build-dir" \
    nice -n 10 "$TOOLCHAIN/cargo" build --locked --offline -j "${JOBS:-4}" --lib --target wasm32-wasip2 -p "$CRATE" \
    > "$OUT/build.log" 2>&1 || { tail -30 "$OUT/build.log"; exit 2; }
  (cd "$OUT/target" && find . -path '*wasm32-wasip2*' -type f \( -name '*.rlib' -o -name '*.rmeta' \) -exec shasum -a 256 {} + | LC_ALL=C sort -k2) > "$2"
  [ -s "$2" ] || { echo "no rlib or rmeta below $OUT/target"; exit 2; }
}

for n in 0 1; do
  build "$n" "$OUT/$n.first"
  build "$n" "$OUT/$n.second"
  total=$(wc -l < "$OUT/$n.first" | tr -d ' ')
  differing=$(diff "$OUT/$n.first" "$OUT/$n.second" | grep -c '^>')
  echo "threads=$n: $differing of $total files differ between two builds"
  diff "$OUT/$n.first" "$OUT/$n.second" | grep '^>' | awk '{print "  " $3}'
  eval "differing_$n=$differing"
done

[ "$differing_0" -gt 0 ] && [ "$differing_1" -eq 0 ] && { echo "proof holds"; exit 0; }
echo "proof does not hold"
exit 1
