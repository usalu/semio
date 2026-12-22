#!/bin/sh
# 🧪️ Runs the Rust tests of the wfc plugin workspace and its five artifact workspaces, one log each: wfc-rust-tests.sh <log dir>
W='✏️s/🔌️plugins/🀄️wfc'; D=$1
run() { SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never repo cargo --store=shared --configuration=prototype -- test --no-fail-fast --workspace --manifest-path "$W/$2Cargo.toml" > "$D/rust-$1.log" 2>&1; echo "$1 exit $? $(date +%T) passed=$(grep -a '^test result' "$D/rust-$1.log" | awk '{p+=$4;f+=$6}END{print p+0" failed="f+0}')"; grep -aE '^test .* FAILED$|^error(\[|:)' "$D/rust-$1.log" | sort -u | cut -c1-240 | head -12; }
run wfc ''
run bitmap '🗿️artifacts/🖼️bitmap/'
run grid2d '🗿️artifacts/🔲️grid2d/'
run wfc2d '🗿️artifacts/◻️2d/'
run grid3d '🗿️artifacts/🧱️grid3d/'
run wfc3d '🗿️artifacts/🧊️3d/'
