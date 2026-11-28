#!/usr/bin/env bash
# 🐚️ Like 🐚️host-capacity-suite.sh, but for a root that is no checkout (an overlay): runs every file from the live checkout ($2) with the absolute path under the root ($1), one bun process per file, and prints "<file> :: <pass/fail counts>".
set -u
root="$1"; live="$2"; tests="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests"
files=(🧾️grant-record/🟦️.ts 🚪️gate/🟦️.ts 🤝️handover/🟦️.ts 🔼️upgrade/🟦️.ts 🔼️upgrade/🤝️mutual/🟦️.ts 🔼️upgrade/👥️agents/🟦️.ts 🔼️upgrade/🌱️grow/🟦️.ts 🔼️upgrade/🚪️gate/🟦️.ts 🎚️elastic-reservation/🟦️.ts 🤲️lend/🟦️.ts 🤲️lend/🚪️gate/🟦️.ts 🪜️phases/🟦️.ts 🪜️phases/🚪️gate/🟦️.ts 🤫️quiet/🟦️.ts 🔐️ledger-update.test.ts 🎟️retained.test.ts ♻️pid-reuse/🟦️.ts 🧾️blockers/🟦️.ts 🛡️warden-hold/🟦️.ts 🧯️progress/🟦️.ts 🚑️priority/🟦️.ts 🚦️starvation/🟦️.ts 🛋️reserve/🟦️.ts 🔒️acquire/🟦️.ts 🔓️release/🟦️.ts 🧭️liveness/🟦️.ts 🥇️essential/🟦️.ts 🪟️windows/🟦️.ts 🧺️unmanaged/🟦️.ts 🪤️foreign-row/🟦️.ts 🔁️round-trip/🟦️.ts 📌️plan-booking/🟦️.ts 🦀️cargo-grant/🟦️.ts)
cd "$live"
for f in "${files[@]}"; do
  [ -f "$root/$tests/$f" ] || { echo "$f :: absent"; continue; }
  counts=$(repo tools exec bun -- test --timeout 120000 "$root/$tests/$f" 2>&1 | grep -E "^ *[0-9]+ (pass|fail)$|^\(fail\)" | head -8 | tr -s ' \n' ' ')
  echo "$f :: $counts"
done
