#!/usr/bin/env bash
T=$(cd "$(dirname "$0")" && pwd); G=$T/🗑️generated; R=/home/deck/semio
"$T/crate-split-check-ret.sh" "$G/adc14-dev3.log" 2000 --manifest-path "$R/✏️s/🧑‍💻dev/🧩️composition/Cargo.toml" --tests; echo "dev check $(tail -1 "$G/adc14-dev3.log")"
"$T/crate-split-check-ret.sh" "$G/adc14-p3d2.log" 2000 --manifest-path "$R/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/Cargo.toml" --tests; echo "p3d check $(tail -1 "$G/adc14-p3d2.log")"
"$T/adc14-test-ret.sh" "$G/adc14-layout-test.log" 2400 --manifest-path "$R/🧰️framework/🔨️modules/🕸️graph/⏯️layout-run/📦️packages/🦀️rust/Cargo.toml"; echo "layout test $(tail -1 "$G/adc14-layout-test.log")"
"$T/adc14-test-ret.sh" "$G/adc14-flow-test.log" 2400 --manifest-path "$R/✏️s/🧑‍💻dev/🌊️flow/Cargo.toml"; echo "flow test $(tail -1 "$G/adc14-flow-test.log")"
