#!/usr/bin/env bash
T=$(cd "$(dirname "$0")" && pwd); G=$T/🗑️generated; R=/home/deck/semio
"$T/adc14-test-ret.sh" "$G/adc14-layout-test10.log" 2400 --manifest-path "$R/🧰️framework/🔨️modules/🕸️graph/⏯️layout-run/📦️packages/🦀️rust/Cargo.toml"; echo "layout test $(tail -1 "$G/adc14-layout-test10.log")"
"$T/adc14-test-ret.sh" "$G/adc14-flow-test5.log" 2400 --manifest-path "$R/✏️s/🧑‍💻dev/🌊️flow/Cargo.toml"; echo "flow test $(tail -1 "$G/adc14-flow-test5.log")"
