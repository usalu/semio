#!/bin/sh
# 🔴️🟢️ Under one build lock: runs the construction laws in ~/.rb/rm before and after the fix, then the metadata laws, and restores rm unless the fixed run passes. Usage (repo root): sh <this file>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@"; }
G="$T/🗑️generated"; backup="$G/construction-law-backup"; mkdir -p "$backup"
J="🧰️framework/🔨️modules/🧵️job"
free=$(df -g . | awk 'NR==2{print $4}'); [ "$free" -ge 6 ] || { echo "disk below floor: ${free} GB"; exit 2; }
files="$J/🛬️receiving/🎟️native-turn/🦀️.rs $J/🛬️receiving/🎟️native-turn/🌱️birth/🦀️.rs $J/🏭️construction/🧪️tests/🧫️fixtures/🔣️.json $J/🏭️construction/🦀️.rs $J/🏭️construction/🧪️tests/🦀️.rs $J/🦀️.rs 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/📨️emission/🎟️capture/🦀️.rs 🧰️framework/🔨️modules/🎯️action-bus/🚪️admission/🦀️.rs"
W="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🚪️native-io/🎟️source/🦀️.rs"
[ -f "$HOME/.rb/rm/$W" ] && files="$files $W"
n=0; for f in $files; do n=$((n+1)); cp "$HOME/.rb/rm/$f" "$backup/$n"; done
restore() { n=0; for f in $files; do n=$((n+1)); cp "$backup/$n" "$HOME/.rb/rm/$f"; done; echo restored rm; }
passed=; trap '[ -n "$passed" ] || restore' EXIT; trap 'exit 130' INT TERM HUP
run() { name=$1; shift; SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$G/b\"" --config "build.build-dir=\"$G/b\"" test "$@" > "$G/$name.log" 2>&1; code=$?; echo "$name exit $code"; grep -a -A8 "^error\[\|^error:\|panicked at\|^test .*FAIL\|^test result" "$G/$name.log" | grep -a -v "^ *|\| - \| + \|^warning" | grep -a -A3 "^error\|panicked\|^test" | cut -c1-600 | head -30; return $code; }
python3 -I "$T/🐍️construction-fix.py" "$HOME/.rb/rm" law || exit 1
python3 -I "$T/🐍️clock-gate.py" "$HOME/.rb/rm" law || exit 1
run construction-red --manifest-path "$HOME/.rb/rm/$J/📦️packages/🦀️rust/Cargo.toml" -p semio-framework-job --features testkit --lib -- original_construction
python3 -I "$T/🐍️construction-fix.py" "$HOME/.rb/rm" fix || exit 1
python3 -I "$T/🐍️clock-gate.py" "$HOME/.rb/rm" fix || exit 1
run construction-green --manifest-path "$HOME/.rb/rm/$J/📦️packages/🦀️rust/Cargo.toml" -p semio-framework-job --features testkit --lib -- original_construction
green=$?
run native-turn-green --manifest-path "$HOME/.rb/rm/$J/🛬️receiving/🎟️native-turn/📦️packages/🦀️rust/Cargo.toml" -p semio-framework-job-native-turn && turn=0 || turn=1
run job-lib-green --manifest-path "$HOME/.rb/rm/$J/📦️packages/🦀️rust/Cargo.toml" -p semio-framework-job --features testkit --lib && lib=0 || lib=1
[ "$green" = 0 ] && [ "$turn" = 0 ] && passed=1
echo "passed=$passed construction=$green native-turn=$turn job-lib=$lib"
