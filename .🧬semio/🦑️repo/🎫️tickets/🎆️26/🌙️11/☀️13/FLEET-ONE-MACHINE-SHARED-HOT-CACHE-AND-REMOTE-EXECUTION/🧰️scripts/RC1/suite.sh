#!/bin/zsh
cd "/Users/ueli/semio-wave-sp/1206/RC1/proof/live/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache" || exit 1
for f in ./🖥️server/🧪️tests/🟦️.ts ./🖥️server/🚦️admission/🧪️tests/🟦️.ts ./🖥️server/🚨️refusals/🧪️tests/🟦️.ts ./🖥️server/🧪️tests/🚦️pressure/🟦️.ts ./🔐️sealed/🧪️tests/🟦️.ts ./🛰️fleet/🧪️tests/🟦️.ts ./🛰️fleet/🧮️client-counters/🧪️tests/🟦️.ts ./📂️entry/🧪️tests/🟦️.ts ./🧠️memory/🧪️tests/🟦️.ts; do
  echo "=== $f"; bun test $f 2>&1 | /usr/bin/grep -E '^\(fail\)|^ *[0-9]+ (pass|fail)|error:' | head -20
done
