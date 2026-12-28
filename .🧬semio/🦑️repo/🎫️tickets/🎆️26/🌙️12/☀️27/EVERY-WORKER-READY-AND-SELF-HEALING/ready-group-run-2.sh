#!/usr/bin/env bash
# Second run of ready-group-stage: composes it again, then the tests that were red in the first run, those of the changed refusal, and the types of what changed since.
export SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1; cd /Users/ueli/Documents/semio || exit 100
H="$(cd "$(dirname "$0")" && pwd)"; S="$HOME/.local/share/semio/ready-group-stage"
python3 -I "$H/ready-true-cause-compose.py" ready-group-stage ready-true-cause-stage ready-tests-repair-stage ready-live-reds-stage torn-snapshot-library-stage promotion-memory-wait-stage || exit 100
T=(
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📦️dependency-capacity/🧪️tests/🟦️.test.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📦️dependency-capacity/🧪️tests/🟦️.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🍽️serving/🧪️tests/🟦️.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🧪️tests/🟦️.ts" \
  "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🧪️tests/📏️meter/🟦️.ts" \
  "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🧪️tests/🟦️.ts" \
  "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🧪️tests/🧹️reclaim/🟦️.ts" \
  "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🧪️tests/🧾️quote/🟦️.test.ts" \
  "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/📏️usage/🧪️tests/🟦️.ts" \
  "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🧪️tests/🟦️.ts" \
  "🧰️framework/🔨️modules/🏃️process/🔒️leases/🧪️tests/🚨️partition-full/🟦️.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🛠️native-compiler/🪟️windows/🧪️tests/🟦️.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧪️tests/🟦️.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🪴️image-growth/🧪️tests/meter.test.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🪴️image-growth/🧪️tests/removal-only.test.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🪴️image-growth/🧪️tests/🟦️.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩹️degraded/🧪️tests/🟦️.test.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🎟️capacity/🧪️tests/degrade.test.ts")
nice -n 15 repo stage test "$S" --language en -- "${T[@]}"; a=$?; echo "== group 2 tests exit $a $(date +%T)"
nice -n 15 repo stage typecheck "$S" --language en -- "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts" "${T[@]:0:4}" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩹️degraded/🧪️tests/🟦️.test.ts" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🎟️capacity/🧪️tests/degrade.test.ts"; b=$?; echo "== group 2 types exit $b $(date +%T)"
[ $a -eq 0 ] && [ $b -eq 0 ]
