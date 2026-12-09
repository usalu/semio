#!/bin/zsh
# 🧮️ Runs the semio hub component's `descriptor_is_fresh` with the semio aggregate lib compiled at one compiler thread (the bound runner of the unit-ceiling law), emitting the descriptor pair; measures the unit's resident peak.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL"
export SEMIO_DESCRIBE_EMIT_DIR="$T/🗑️generated/descriptors"; export CARGO_UNSTABLE_PROFILE_RUSTFLAGS=true
"$T/peak.sh" "$T/🗑️generated/descriptors/peak.txt" &
"$T/hub-cargo.sh" "🌎️hub/🧩️compositions/🗄️stdio/🧩️component/📦️packages/🦀️rust" test --no-fail-fast -p semio-hub-stdio-semio-component --lib --message-format short --config 'profile.dev.package.semio-hub-stdio-semio.rustflags=["-Zthreads=1"]' --config 'profile.test.package.semio-hub-stdio-semio.rustflags=["-Zthreads=1"]' -- descriptor_is_fresh --test-threads=1 2>&1 | grep -vE "warning|^ +[0-9]+ [|+-]|^ *[|=]|^$|help:|note:|-->"
echo "=== EXIT ${pipestatus[1]}"
find /Users/ueli/Documents/semio/.cache/b/tmp/xlsx-align/build/debug/build/semio-hub-stdio-semio-component -type f -perm +111 -not -name "*.so" -not -name "*.dylib" -delete 2>/dev/null
