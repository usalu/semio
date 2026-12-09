#!/bin/zsh
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END"
run(){ n="$1"; shift; SEMIO_LANGUAGE=en repo test-file "$@" > "$T/🗑️generated/octet-$n.txt" 2>&1; echo "exit $?" >> "$T/🗑️generated/octet-$n.txt"; }
run sqlite "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts"
run bmp "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧩️suite/🟦️.ts"
run composition "✏️s/🧪️tests/🏘️plugin-composition/🖨️raster-decoded-image/🟦️.ts"
run receiving "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/receiving.test.ts"
