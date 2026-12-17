#!/usr/bin/env bash
# 🚦 Waits for the machine slot, then runs the m5d12 package once as a compile check and once as the tests, retrying a 143 end.
t=$(cd "$(dirname "$0")" && pwd); g=$t/🗑️generated
free(){ grep -aq '^exit' "$g/m3d13-t22.log" 2>/dev/null && return 0; local l; l=$(grep -a '^exit' "$g/m3d13-c9.log" 2>/dev/null | tail -1); [ -n "$l" ] && [ "$l" != "exit 0" ] && [ "$l" != "exit 143" ] && return 0; return 1; }
until free; do sleep 30; done
while pgrep -f "wasm-bindgen" >/dev/null 2>&1 && tail -c 400 "$g/off13b-generate.log" 2>/dev/null | grep -aqi "bindgen\|generat"; do sleep 30; done
run(){ for try in 1 2 3 4; do "$t/im12-ret.sh" "$1" 2500 "${@:2}" --manifest-path "$g/m5d12-pkgx/Cargo.toml" --features testkit; grep -aq '^exit 143' "$1" || break; sleep 240; done; }
run "$g/m5d12-14c.log" --no-run --test retained-mutation
grep -aq '^exit 0' "$g/m5d12-14c.log" || exit 1
run "$g/m5d12-14.log" --test retained-mutation
