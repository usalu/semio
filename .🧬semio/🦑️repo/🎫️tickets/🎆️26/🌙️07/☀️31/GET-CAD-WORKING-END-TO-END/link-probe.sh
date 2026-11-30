#!/bin/sh
# 🔗️ Measures the linker of ONE test executable. Runs inside admit.sh (`sh admit.sh 5120 2 sh link-probe.sh <name> <cwd> <cargo args...>`): samples every second the resident size of every process of the tree whose command is a linker (ld, ld64, cc, clang, rust-lld, collect2) or the compiler, and writes `<command> <max MB>` lines plus the size of the produced executables to $G/link-<name>.txt.
# Usage: link-probe.sh <name> <cwd> <cargo args...>
name=$1; dir=$2; shift 2
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated"
out="$G/link-$name.txt"; : > "$out"
unset RUSTC_WRAPPER
export CARGO_BUILD_RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR=/Users/ueli/t/cad-test CARGO_BUILD_RUSTC=/Users/ueli/t/cad-bin/rustc-bound CARGO_BUILD_BUILD_DIR=/Users/ueli/t/cad-test-b
unset CARGO_HOME
export PATH=/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH
tree() { for c in $(pgrep -P "$1"); do tree "$c"; done; echo "$1"; }
cd "$dir" || exit 2
cargo +nightly-2026-07-20 "$@" > "$G/link-$name.log" 2>&1 &
cp=$!
tmp=$(mktemp)
while kill -0 $cp 2>/dev/null; do
  for q in $(tree $cp); do
    ps -p "$q" -o rss=,command= 2>/dev/null | awk '{r=$1; n=$2; sub(/.*\//,"",n); for(i=2;i<=NF;i++){ if($i=="--crate-name"){n=$(i+1); for(j=2;j<=NF;j++) if($j=="--test") n=n"[test]"}} print n, r/1024}' >> "$tmp"
  done
  sleep 1
done
wait $cp; code=$?
awk '{if($2>m[$1])m[$1]=$2}END{for(k in m)printf "%s %.0f MB\n",k,m[k]}' "$tmp" | sort -k2 -n -r >> "$out"
echo "cargo exit $code" >> "$out"
rm -f "$tmp"
exit $code
