#!/bin/sh
# 🧪️ Central build rounds: sh central-tests.sh <round> <part …> with the parts core, wgpu, plugins, plugins-without-bim, hub; results: 🗑️generated/shared/round-<round>-<part>.txt
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR"; S="$T/🗑️generated/shared"; export NATIVE_FIRST=1; N="$1"; shift
incoming() { { grep -q "failed to read .*Cargo.toml" "$1" && grep -q "No such file or directory" "$1"; } || LC_ALL=C grep -aqE "couldn't (find file|read) .*\.rs" "$1"; }
check() {
  for wait in 1 2 3 4 5 6 7 8; do
    sh "$T/native-cargo.sh" check --offline --keep-going "$@" > "$S/round-$R.log" 2>&1; code=$?
    grep -aq " Checking " "$S/round-$R.log" && break
    incoming "$S/round-$R.log" || grep -aq "Capacity execution failed" "$S/round-$R.log" || break
    sleep 30
  done
  echo "exit $code"; python3 "$T/errors.py" "$S/round-$R.log"
}
tests() {
  left="$*"; : > "$S/$R.broken"
  for attempt in 1 2 3 4 5; do
    for wait in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15; do sh "$T/mcp-tests.sh" "$R" $left > "$S/$R.tmp" 2>&1; incoming "$S/native-$R.log" || break; sleep 60; done
    broken="$(grep -o 'could not compile `[^`]*`' "$S/$R.tmp" | cut -d'`' -f2 | sort -u)"; [ -n "$broken" ] || break
    cat "$S/$R.tmp" >> "$S/$R.broken"
    for crate in $broken; do left="$(echo " $left " | sed "s/ -p $crate / /")"; done
  done
  [ ! -s "$S/$R.broken" ] || { echo "## left out because they do not compile"; cat "$S/$R.broken"; } >> "$S/$R.tmp"
}
for part in "$@"; do R="$N-$part"; case "$part" in
  core) tests $(tr ' ' '\n' < "$S/test-packages.txt" | grep -v "^-p$" | grep -v wgpu | sed 's/^/-p /') --features semio-os-store-durable-group-tests/durable-group-testing;;
  wgpu) tests $(tr ' ' '\n' < "$S/test-packages.txt" | grep wgpu | sed 's/^/-p /');;
  plugins) check --manifest-path "aggregate/Cargo.toml" > "$S/$R.tmp";;
  plugins-without-bim) check --manifest-path "aggregate-without-bim/Cargo.toml" > "$S/$R.tmp";;
  hub) check --tests --manifest-path "🌎️hub/Cargo.toml" $(sed 's/^/-p /' "$T/crates-hub.txt") > "$S/$R.tmp";;
esac; mv "$S/$R.tmp" "$S/round-$R.txt"; done
