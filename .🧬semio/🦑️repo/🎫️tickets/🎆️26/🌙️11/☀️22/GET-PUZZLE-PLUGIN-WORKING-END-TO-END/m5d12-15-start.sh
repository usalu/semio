#!/usr/bin/env bash
# 🚦 Waits for a free run slot, then runs the m5d12 package once as a compile check and once as the tests, retrying a 143 end.
t=$(cd "$(dirname "$0")" && pwd); g=$t/🗑️generated
until grep -aq '^exit [0-9]' "$g/off13b-build.log" 2>/dev/null; do sleep 30; done
run(){ for try in 1 2 3 4; do "$t/im12-ret.sh" "$1" 2500 "${@:2}" --manifest-path "$g/m5d12-pkgx/Cargo.toml" --features testkit; grep -aq '^exit 143' "$1" || break; sleep 240; done; }
run "$g/m5d12-15c.log" --no-run --test retained-mutation
grep -aq '^exit 0' "$g/m5d12-15c.log" || exit 1
run "$g/m5d12-15.log" --test retained-mutation
