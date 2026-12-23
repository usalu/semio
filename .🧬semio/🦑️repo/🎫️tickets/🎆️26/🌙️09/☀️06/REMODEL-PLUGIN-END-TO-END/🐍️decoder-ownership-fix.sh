#!/bin/sh
# 🧮️ Under one build lock: applies the per-command decoder credit and its law to ~/.rb/rm, runs the metadata laws, and always restores rm: the change ships after the coming release cut. Usage (repo root): sh <this file>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@"; }
base="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime"
value="🧰️framework/🔨️modules/🌱️value"; job="🧰️framework/🔨️modules/🧵️job"
G="$T/🗑️generated"; backup="$G/decoder-ownership-backup"; mkdir -p "$backup"
files="$value/🫴️receiving/🦀️.rs $value/🛬️decode/🫴️recipient/🔁️continuation/🦀️.rs $job/🛬️receiving/🎟️state/🦀️.rs $job/⏱️context/🦀️.rs $job/⏱️context/🛬️owned/🦀️.rs $base/🎞️command/📥️custody/🛂️manifest/metadata.rs $base/🎞️command/📥️custody/🛂️manifest/🦀️.rs $base/🎞️command/📥️custody/🛂️manifest/metadata-tests.rs $base/🧰️ops/🧪️tests/original-view-read.rs"
free=$(df -m . | awk 'NR==2{print $4}'); [ "$free" -ge 2560 ] || { echo "disk below floor: ${free} MB"; exit 2; }
n=0; for f in $files; do n=$((n+1)); cp "$HOME/.rb/rm/$f" "$backup/$n"; done
restore() { n=0; for f in $files; do n=$((n+1)); cp "$backup/$n" "$HOME/.rb/rm/$f"; done; echo restored rm; }
python3 -I "$T/🐍️decoder-ownership-fix.py" "$HOME/.rb/rm" || { restore; exit 1; }
SEMIO_UNIT_CACHE_REMOTE=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$G/b\"" --config "build.build-dir=\"$G/b\"" test --manifest-path "$HOME/.rb/rm/$base/🧰️ops/📦️packages/🦀️rust/Cargo.toml" -p semio-plugin-runtime-ops --features original-actor-context-testing --test original-surface-view-read -- original_manifest_metadata > "$G/decoder-ownership.log" 2>&1
echo ops exit $?
restore
grep -a -A12 "^error\[\|^error:\|panicked at\|^test \|^test result" "$G/decoder-ownership.log" | grep -a -v "^ *|\| - \| + \|^warning" | cut -c1-900 | head -60
