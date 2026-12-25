#!/bin/sh
# 🧷️ Under one build lock: copies the moved-cause text and the numbered ceiling refusal into ~/.rb/rm, runs the framework job laws and restores rm unless they pass. Usage (repo root): sh <this file>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@"; }
G="$T/🗑️generated"; J="🧰️framework/🔨️modules/🧵️job"; backup="$G/moved-cause-backup"; mkdir -p "$backup"
free=$(df -g . | awk 'NR==2{print $4}'); [ "$free" -ge 6 ] || { echo "disk below floor: ${free} GB"; exit 2; }
files="$J/🏭️construction/🦀️.rs $J/🏭️construction/🧪️tests/🦀️.rs 🧰️framework/🔨️modules/🌱️value/🛬️decode/🛂️allocation/🦀️.rs"
n=0; for f in $files; do n=$((n+1)); cp "$HOME/.rb/rm/$f" "$backup/$n"; done
restore() { n=0; for f in $files; do n=$((n+1)); cp "$backup/$n" "$HOME/.rb/rm/$f"; done; echo restored rm; }
passed=; trap '[ -n "$passed" ] || restore' EXIT; trap 'exit 130' INT TERM HUP
for f in $files; do cp "$f" "$HOME/.rb/rm/$f"; done
SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$G/b\"" --config "build.build-dir=\"$G/b\"" test --manifest-path "$HOME/.rb/rm/$J/📦️packages/🦀️rust/Cargo.toml" -p semio-framework-job --features testkit --lib > "$G/moved-cause.log" 2>&1 && passed=1
echo "passed=$passed"; grep -a -A6 "^error\|panicked at\|^test result\|FAILED" "$G/moved-cause.log" | cut -c1-500 | head -30
