#!/bin/sh
# 🌪️ Under one build lock: runs the burst law in ~/.rb/rm against its current code and restores rm unless it passes. Usage (repo root): sh <this file>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@"; }
G="$T/🗑️generated"; backup="$G/burst-law-backup"; mkdir -p "$backup"
base="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime"; D="$base/🎞️command/📥️custody/🛂️manifest"; J="🧰️framework/🔨️modules/🧵️job"
free=$(df -g . | awk 'NR==2{print $4}'); [ "$free" -ge 6 ] || { echo "disk below floor: ${free} GB"; exit 2; }
files="$D/metadata-tests.rs $D/🦀️.rs $D/metadata.json $base/🧰️ops/🧪️tests/original-view-read.rs"
n=0; for f in $files; do n=$((n+1)); cp "$HOME/.rb/rm/$f" "$backup/$n"; done
restore() { n=0; for f in $files; do n=$((n+1)); cp "$backup/$n" "$HOME/.rb/rm/$f"; done; echo restored rm; }
passed=; trap '[ -n "$passed" ] || restore' EXIT; trap 'exit 130' INT TERM HUP
run() { SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$G/b\"" --config "build.build-dir=\"$G/b\"" test --manifest-path "$HOME/.rb/rm/$base/🧰️ops/📦️packages/🦀️rust/Cargo.toml" -p semio-plugin-runtime-ops --features original-actor-context-testing --test original-surface-view-read -- original_manifest_metadata > "$G/$1.log" 2>&1; code=$?; echo "$1 exit $code"; grep -a -A8 "^error\[\|^error:\|panicked at\|^test \|^test result" "$G/$1.log" | grep -a -v "^ *|\| - \| + \|^warning" | grep -a -A3 "^error\|panicked\|^test" | cut -c1-700 | head -40; return $code; }
python3 "$T/🐍️burst-law.py" "$HOME/.rb/rm" || exit 1
run burst && passed=1
