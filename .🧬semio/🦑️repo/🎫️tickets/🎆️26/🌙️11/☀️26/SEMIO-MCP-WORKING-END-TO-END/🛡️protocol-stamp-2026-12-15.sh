#!/bin/sh
cd /Users/ueli/Documents/semio
BUN=$(ls -d ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
P="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission"
while true; do
 D=$($BUN -e "import {admissionProtocolDigestV1 as f} from './$P/🔏️protocol/🟦️.ts'; import {readFileSync} from 'node:fs'; console.log(f(JSON.parse(readFileSync('./$P/🧬️schema/🔣️.json','utf8'))))" 2>/dev/null)
 M=$(grep '^protocol = ' "$P/📦️packages/🦀️rust/Cargo.toml" | cut -d'"' -f2)
 if [ -n "$D" ] && [ ${#D} -eq 64 ] && [ "$D" != "$M" ]; then sed -i '' "s/^protocol = \"[a-f0-9]*\"/protocol = \"$D\"/" "$P/📦️packages/🦀️rust/Cargo.toml"; echo "$(date +%H:%M:%S) restamped $M -> $D"; fi
 sleep 20
done
