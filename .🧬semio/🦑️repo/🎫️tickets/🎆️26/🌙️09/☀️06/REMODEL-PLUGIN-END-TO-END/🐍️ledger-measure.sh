#!/bin/sh
# 📏️ Under one build lock: injects the decoder ledger measurement into ~/.rb/rm, runs it and always restores rm. Usage (repo root): sh <this file> [name]
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@"; }
G="$T/🗑️generated"; name="${1:-ledger-measure}"; backup="$G/ledger-measure-backup"; mkdir -p "$backup"
base="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime"; D="$base/🎞️command/📥️custody/🛂️manifest"
free=$(df -g . | awk 'NR==2{print $4}'); [ "$free" -ge 6 ] || { echo "disk below floor: ${free} GB"; exit 2; }
files="$D/metadata-tests.rs $D/🦀️.rs $base/🧰️ops/🧪️tests/original-view-read.rs"
n=0; for f in $files; do n=$((n+1)); cp "$HOME/.rb/rm/$f" "$backup/$n"; done
restore() { n=0; for f in $files; do n=$((n+1)); cp "$backup/$n" "$HOME/.rb/rm/$f"; done; echo restored rm; }
trap restore EXIT; trap 'exit 130' INT TERM HUP
python3 -I "$T/🐍️ledger-measure.py" "$HOME/.rb/rm" || exit 1
SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$G/b\"" --config "build.build-dir=\"$G/b\"" test --manifest-path "$HOME/.rb/rm/$base/🧰️ops/📦️packages/🦀️rust/Cargo.toml" -p semio-plugin-runtime-ops --features original-actor-context-testing --test original-surface-view-read -- original_manifest_metadata_ledger_measure --nocapture > "$G/$name.log" 2>&1
echo "$name exit $?"; grep -a "^MEASURE\|^error\|panicked\|^test result" "$G/$name.log" | cut -c1-600
