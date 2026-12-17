#!/usr/bin/env bash
# 🔬️ Runs only the listed fixture cases of the trace package once, with backtraces.
t=$(cd "$(dirname "$0")" && pwd); g=$t/🗑️generated
export M5_CASES=splice-inserts-part RUST_BACKTRACE=1
for try in 1 2 3; do "$t/im12-ret.sh" "$g/m5d12-16t.log" 2500 --test retained-mutation --manifest-path "$g/m5d12-pkgt/Cargo.toml" --features testkit; grep -aq '^exit 143' "$g/m5d12-16t.log" || break; sleep 240; done
