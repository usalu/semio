#!/usr/bin/env bash
# Usage: land.sh <plant>...   copies the proven candidate 🗑️generated/volume-cure/cand/<plant>.json over the catalog file and keeps the candidate and its evidence (check CLI, guards, whole-asset validation) in 🗑️generated/volume-cure/landed; refuses unless the last validation line of the plant says VALID with 0 findings, its check file shows ✓ and no ✗ and its guard file ends with ✓, each of them newer than the candidate
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; K="$(cd "$HERE/../.." && pwd)"; ROOT="$(cd "$K/../../../../../../.." && pwd)"
S="$ROOT/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation"; O="$K/🗑️generated/volume-cure"; mkdir -p "$O/landed"
for plant in "$@"; do
  cand="$O/cand/$plant.json"
  line="$(grep "^$plant exit" "$O/cand-run/summary.txt" | tail -1)"
  case "$line" in *"VALID file/cand (file as it is): schema 0, validateAsset 0, checkVolumes 0"*) ;; *) echo "$plant NOT landed: validation says: $line"; continue ;; esac
  case "$line" in *INVALID*) echo "$plant NOT landed: $line"; continue ;; esac
  if ! grep -q '✓' "$O/proof/$plant.check.txt" || grep -q '✗' "$O/proof/$plant.check.txt"; then echo "$plant NOT landed: check CLI"; continue; fi
  if [ "$(tail -1 "$O/proof/$plant.guard.txt")" != "GUARD $plant: ✓" ]; then echo "$plant NOT landed: guard"; continue; fi
  stale=""; for proof in "$O/proof/$plant.check.txt" "$O/proof/$plant.guard.txt" "$O/cand-run/$plant.txt"; do [ "$proof" -nt "$cand" ] || stale="$proof"; done
  if [ -n "$stale" ]; then echo "$plant NOT landed: $(basename "$stale") is older than the candidate"; continue; fi
  cp "$cand" "$S/$plant/🔣️.json" && cp "$cand" "$O/proof/$plant.check.txt" "$O/proof/$plant.guard.txt" "$O/landed/" && cp "$O/cand-run/$plant.txt" "$O/landed/$plant.validate.txt"
  echo "$plant landed: $(shasum -a 256 "$S/$plant/🔣️.json" | cut -c1-16) $(wc -c < "$S/$plant/🔣️.json") bytes | $line"
done | tee -a "$O/landed/summary.txt"
