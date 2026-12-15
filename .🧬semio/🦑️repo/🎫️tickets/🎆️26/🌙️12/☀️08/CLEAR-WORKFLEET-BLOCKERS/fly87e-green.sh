#!/bin/zsh
cd /Users/ueli/Documents/semio || exit 2
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/fly83"
export SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off
S="$G/g87e.status"
until /usr/bin/grep -q DONE "$G/g87d.status" 2>/dev/null; do sleep 15; done
repo cargo --store=shared --configuration=prototype -- test -p semio-framework-native-image-grow > "$G/g87e-grow.txt" 2>&1; echo "$(date +%H:%M) grow rc=$? $(/usr/bin/grep -aE '^test result' $G/g87e-grow.txt | head -3 | tr '\n' ' ')" >> "$S"
for f in "🧰️framework/🔨️modules/🏃️process/💿️image-detach/🧪️tests/🟦️.ts" "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🧪️tests/🟦️.ts" "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🧪️tests/🟦️.ts" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🏦️funded/🟦️.ts"; do
  n=$(basename $(dirname $(dirname $f))); repo test-file "$f" > "$G/g87e-$n.txt" 2>&1; echo "$(date +%H:%M) bun $n rc=$? $(/usr/bin/grep -aE '^ *[0-9]+ (pass|fail)$' $G/g87e-$n.txt | tr '\n' ' ')" >> "$S"
done
echo DONE >> "$S"
