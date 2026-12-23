#!/bin/sh
# 🧪️ Under one build lock: applies one patch script to ~/.rb/rm, runs the runtime-ops metadata laws, and restores the listed rm files unless every law passes. Usage (repo root): sh <this file> <patch.py> <log name> <patched file>...
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@"; }
base="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime"
G="$T/🗑️generated"; patch="$1"; log="$G/$2.log"; shift 2; backup="$G/$$-backup"; mkdir -p "$backup"
free=$(df -g . | awk 'NR==2{print $4}'); [ "$free" -ge 6 ] || { echo "disk below floor: ${free} GB"; exit 2; }
n=0; for f in "$@"; do n=$((n+1)); cp "$HOME/.rb/rm/$f" "$backup/$n"; done
restore() { n=0; for f in "$@"; do n=$((n+1)); cp "$backup/$n" "$HOME/.rb/rm/$f"; done; echo restored rm; }
passed=; trap '[ -n "$passed" ] || restore "$@"' EXIT; trap 'exit 130' INT TERM HUP
python3 -I "$T/$patch" "$HOME/.rb/rm" || exit 1
SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$G/b\"" --config "build.build-dir=\"$G/b\"" test --manifest-path "$HOME/.rb/rm/$base/🧰️ops/📦️packages/🦀️rust/Cargo.toml" -p semio-plugin-runtime-ops --features original-actor-context-testing --test original-surface-view-read -- original_manifest_metadata > "$log" 2>&1
code=$?; echo ops exit $code; [ "$code" -ne 0 ] || passed=1; rm -rf "$backup"
grep -a -A12 "^error\[\|^error:\|panicked at\|^test \|^test result" "$log" | grep -a -v "^ *|\| - \| + \|^warning" | cut -c1-900 | head -50
