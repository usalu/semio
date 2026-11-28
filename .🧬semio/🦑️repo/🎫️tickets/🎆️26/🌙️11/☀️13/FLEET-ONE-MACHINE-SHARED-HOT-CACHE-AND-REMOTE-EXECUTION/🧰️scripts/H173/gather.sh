#!/bin/zsh
# usage: gather.sh -> builds the proof overlay of the stage plus the existing tests, prints the proof test files
cd /Users/ueli/Documents/semio || exit 1
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
S=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H173/stage/tree
python3 "$(dirname "$0")/make-proof.py" p "$S" \
 --also "$B/🌐️remote-cache/🧪️tests/🟦️.ts" \
 --also "$B/🌐️remote-cache/🧹️collector/🧪️tests/🟦️.ts" \
 --also "$B/🌐️remote-cache/📐️blob-bound/🧪️tests/🟦️.ts" \
 --also "$B/🌐️remote-cache/📐️blob-bound/🛡️graph-class/🧪️tests/🟦️.ts" \
 --also "$B/🌐️remote-cache/🏷️retention/🧪️tests/🟦️.ts" \
 --also "$B/🌐️remote-cache/🖥️server/🧪️tests/🟦️.ts" \
 --also "$B/🌐️remote-cache/🖥️server/🧪️tests/📈️counters/🟦️.ts" \
 --also "$B/🌐️remote-cache/🖥️server/🧪️tests/🚧️admission/🟦️.ts" \
 --also "$B/🌐️remote-cache/🖥️server/🧪️tests/🌊️volume-relief/🟦️.ts" \
 --also "$B/🌐️remote-cache/🖥️server/🧪️tests/🧭️heads/🟦️.ts" \
 --also "$B/🌐️remote-execution/🛰️sidecar/🧪️tests/🔁️restart/🟦️.ts" \
 --also "$B/🌐️remote-execution/🛰️sidecar/🧪️tests/🧮️closure/🟦️.ts" \
 --also "$B/🌐️remote-execution/🛰️sidecar/🧪️tests/📇️code-record/🟦️.ts" \
 --also "$B/🧹️cache-gc/🧪️tests/🟦️.ts" \
 --also "$B/🧹️cache-gc/🧪️tests/🔬️verify/🟦️.ts"
