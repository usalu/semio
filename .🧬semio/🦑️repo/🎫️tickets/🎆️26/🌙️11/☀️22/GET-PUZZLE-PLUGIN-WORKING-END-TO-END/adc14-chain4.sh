#!/usr/bin/env bash
T=$(cd "$(dirname "$0")" && pwd); G=$T/🗑️generated; R=/home/deck/semio
"$T/adc14-test-ret.sh" "$G/adc14-layout-test8.log" 2400 --manifest-path "$R/🧰️framework/🔨️modules/🕸️graph/⏯️layout-run/📦️packages/🦀️rust/Cargo.toml" -- layout_run_is_independent; echo "layout test $(tail -1 "$G/adc14-layout-test8.log")"
"$T/adc14-test-ret.sh" "$G/adc14-flow-test3.log" 2400 --manifest-path "$R/✏️s/🧑‍💻dev/🌊️flow/Cargo.toml"; echo "flow test $(tail -1 "$G/adc14-flow-test3.log")"
"$T/adc14-check-ret.sh" "$G/adc14-dev6.log" 2000 --manifest-path "$R/✏️s/🧑‍💻dev/🧩️composition/Cargo.toml" --tests; echo "dev check $(tail -1 "$G/adc14-dev6.log")"
