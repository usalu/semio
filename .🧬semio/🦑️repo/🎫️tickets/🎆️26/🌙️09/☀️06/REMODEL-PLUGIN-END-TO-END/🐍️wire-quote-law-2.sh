#!/bin/sh
# 🔴️🟢️ One hold of the ticket build lock: the declared-maximum law against the previous command producer in ~/.rb/rm, then with the counted-length quote, then the moved-cause and numbered-refusal laws. rm keeps only what passes. Usage (repo root): sh <this file>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@"; }
export SEMIO_TICKET_BUILD_LOCKED=1
G="$T/🗑️generated"; P="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"; R="$P/🎮️command/🎟️typed/🏃️runtime"; O="$P/📜️declaration/👷️job/🎮️command/🧬️op-binary/🦀️.rs"
backup="$G/wire-quote-backup"; mkdir -p "$backup"
free=$(df -g . | awk 'NR==2{print $4}'); [ "$free" -ge 6 ] || { echo "disk below floor: ${free} GB"; exit 2; }
tests="$R/🦀️.rs $R/limit.json $R/limit.schema.json"
n=0; for f in $tests "$O"; do n=$((n+1)); cp "$HOME/.rb/rm/$f" "$backup/$n"; done
restore() { n=0; for f in $tests "$O"; do n=$((n+1)); cp "$backup/$n" "$HOME/.rb/rm/$f"; done; echo restored rm; }
passed=; trap '[ -n "$passed" ] || restore' EXIT; trap 'exit 130' INT TERM HUP
run() { SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$G/b\"" --config "build.build-dir=\"$G/b\"" test --manifest-path "$HOME/.rb/rm/$P/🎮️command/📦️packages/🦀️rust/Cargo.toml" -p semio-plugin-command --lib -- "$2" > "$G/$1.log" 2>&1; echo "$1 exit $?"; grep -a -A4 "^error\|panicked at\|^test \|^test result\|^running" "$G/$1.log" | grep -a "^error\|panicked\|^test\|^running\|charged\|assert\|-->" | cut -c1-400 | head -30; }
fixture="$P/🧪️tests/🧬️mutation-fixtures-surface/🫴️file-action-laws"; [ -d "$HOME/.rb/rm/$fixture" ] || cp -R "$fixture" "$HOME/.rb/rm/$fixture"
for f in $tests; do cp "$f" "$HOME/.rb/rm/$f"; done
run wire-quote-red a_declared_maximum_is_only_a_ceiling
cp "$O" "$HOME/.rb/rm/$O"
run wire-quote-green original_typed_command::runtime::
! { grep -a -q "^test result: ok" "$G/wire-quote-green.log" && grep -a -q "a_declared_maximum_is_only_a_ceiling.* ok" "$G/wire-quote-green.log"; } || passed=1
echo "wire quote passed=$passed"
