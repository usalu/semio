#!/bin/sh
# 🔴️🟢️ Under one build lock: runs the bounded-turn Pack law against the previous receiver in ~/.rb/rm, then with the fix, and restores rm unless the fixed run passes. Usage (repo root): sh <this file>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@"; }
G="$T/🗑️generated"; P="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🛬️receiving"; backup="$G/pack-law-backup"; mkdir -p "$backup"
free=$(df -g . | awk 'NR==2{print $4}'); [ "$free" -ge 6 ] || { echo "disk below floor: ${free} GB"; exit 2; }
files="$P/📥️pack/🦀️.rs $P/📥️pack/🧪️tests/🦀️.rs $P/📥️pack/🧪️tests/🔣️.json"
n=0; for f in $files; do n=$((n+1)); cp "$HOME/.rb/rm/$f" "$backup/$n"; done
passed=; trap '[ -n "$passed" ] || restore' EXIT; trap 'exit 130' INT TERM HUP
restore() { n=0; for f in $files; do n=$((n+1)); cp "$backup/$n" "$HOME/.rb/rm/$f"; done; echo restored rm; }
cp "$P/📥️pack/🧪️tests/🦀️.rs" "$HOME/.rb/rm/$P/📥️pack/🧪️tests/🦀️.rs"; cp "$P/📥️pack/🧪️tests/🔣️.json" "$HOME/.rb/rm/$P/📥️pack/🧪️tests/🔣️.json"
run() { SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$G/b\"" --config "build.build-dir=\"$G/b\"" test --manifest-path "$HOME/.rb/rm/$P/📦️packages/🦀️rust/Cargo.toml" -p semio-plugin-job-receiving --lib -- original_pack original_value original_media original_intrinsic original_transaction_origin > "$G/$1.log" 2>&1; echo "$1 exit $?"; grep -a -A8 "^error\[\|^error:\|panicked at\|^test \|^test result" "$G/$1.log" | grep -a -v "^ *|\| - \| + \|^warning" | grep -a -A2 "^error\|panicked\|^test" | cut -c1-600 | head -40; }
run pack-red
python3 -I "$T/🐍️receiver-fix.py" "$HOME/.rb/rm" pack || exit 1
run pack-green
! grep -a -q "^test result: ok" "$G/pack-green.log" || passed=1
