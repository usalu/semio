#!/bin/sh
# 🔴️🟢️ Under one build lock: runs the bounded-turn member open law against the previous ordinal receiver in ~/.rb/rm, then with the fix, and restores rm unless the fixed run passes. Usage (repo root): sh <this file>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@"; }
G="$T/🗑️generated"; backup="$G/ordinal-law-backup"; mkdir -p "$backup"
V="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/🧬️schema/🧬️mutations"
S="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🏭️operation/🫴️ordinal/🦀️.rs"
free=$(df -g . | awk 'NR==2{print $4}'); [ "$free" -ge 6 ] || { echo "disk below floor: ${free} GB"; exit 2; }
files="$S $V/🧪️tests/🔬️ordinal/🦀️.rs"
n=0; for f in $files; do n=$((n+1)); cp "$HOME/.rb/rm/$f" "$backup/$n"; done
passed=; trap '[ -n "$passed" ] || restore' EXIT; trap 'exit 130' INT TERM HUP
restore() { n=0; for f in $files; do n=$((n+1)); cp "$backup/$n" "$HOME/.rb/rm/$f"; done; echo restored rm; }
cp "$V/🧪️tests/🔬️ordinal/🦀️.rs" "$HOME/.rb/rm/$V/🧪️tests/🔬️ordinal/🦀️.rs"
run() { SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$G/b\"" --config "build.build-dir=\"$G/b\"" test --manifest-path "$HOME/.rb/rm/$V/📦️packages/🦀️rust/Cargo.toml" -p semio-s-artifact-stdio-semio-value-mutations --test original-ordinal > "$G/$1.log" 2>&1; echo "$1 exit $?"; grep -a -A8 "^error\[\|^error:\|panicked at\|^test \|^test result" "$G/$1.log" | grep -a -v "^ *|\| - \| + \|^warning" | grep -a -A2 "^error\|panicked\|^test" | cut -c1-600 | head -40; }
run ordinal-red
python3 -I "$T/🐍️receiver-fix.py" "$HOME/.rb/rm" ordinal || exit 1
run ordinal-green
! grep -a -q "^test result: ok" "$G/ordinal-green.log" || passed=1
