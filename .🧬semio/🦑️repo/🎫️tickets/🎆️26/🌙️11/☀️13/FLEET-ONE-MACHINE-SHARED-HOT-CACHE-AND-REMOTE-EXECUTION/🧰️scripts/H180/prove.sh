#!/bin/zsh
# usage (cwd = checkout): prove.sh <jsonl> <budget-seconds>   takes a proof slot, builds the proof overlay of stage-H122 + stage-H180, runs the selected test files on idle workers, releases the slot
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
out=$1; budget=$2
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
slot=""
for attempt in $(seq 1 40); do
  for n in 1 2 3 4; do
    d="$T/wave-1127/proof-slots/slot-$n"
    if mkdir "$d" 2>/dev/null; then slot=$d; break 2; fi
    age=$(( $(date +%s) - $(tail -1 "$d/owner" 2>/dev/null || echo 0) ))
    if [ $age -gt 1800 ]; then rm -r "$d"; if mkdir "$d" 2>/dev/null; then slot=$d; break 2; fi; fi
  done
  sleep 60
done
[ -z "$slot" ] && { echo "no slot"; exit 2; }
printf 'H180\n%s\n' "$(date +%s)" > "$slot/owner"
trap 'rm -r "$slot"' EXIT
ONLY="📒️eviction-rows|🛡️retention/🧪️tests|📏️image-unit/🧪️tests|🗂️owners/🧪️tests|🔒️lane-held|🔐️ownership|🧱️units/🧪️tests|🌱️incremental/🧪️tests|🏠️local-outputs/🧪️tests/🟦️.ts|🗑️removal/🧪️tests|🧹️ticket-generated/🧪️tests|🩺️doctor/🧪️tests/🟦️.ts" \
EXTRA="$L/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🌱️incremental/🧪️tests/🟦️.ts|$L/🧼️workspace-cleanup/🏠️local-outputs/🧪️tests/🟦️.ts|$L/🧼️workspace-cleanup/🗑️removal/🧪️tests/🟦️.ts|$L/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧹️ticket-generated/🧪️tests/🟦️.ts|$L/🏗️build/🩺️doctor/🧪️tests/🟦️.ts" \
python3 "$T/🧰️scripts/H180/make-stage-proof.py" "$T/🧰️scripts/H180/proof" "$SP/H122/stage-H122" "$SP/H180/stage-H180" > "$out.files" || exit 1
rm -f "$out"; sleep 150
for attempt in $(seq 1 25); do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H155/offload-proof.ts" "$out" "$budget" 2 < "$out.files" > "$out.out" 2>&1
  [ $(grep -c '"kind":"ran"' "$out") -ge $(wc -l < "$out.files") ] && break
  sed -i '' '/"kind":"local"/d' "$out"; sleep 45
done
rm -rf "$T/🧰️scripts/H180/proof"
