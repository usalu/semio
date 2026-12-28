#!/usr/bin/env bash
# Tests and types of the code outside the ticket folders in m22-own-work-stage.
export SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1; cd /Users/ueli/Documents/semio || exit 100
sh "$(dirname "$0")/stream-decoding-checks.sh"
sh "$(dirname "$0")/damaged-names-guard-checks.sh"
sh "$(dirname "$0")/unit-cache-decoding-checks.sh"
S="$HOME/.local/share/semio/m22-own-work-stage"; T=(); C=()
while IFS= read -r p; do C+=("$p"); grep -qE 'bun:test|vitest' "$S/tree/$p" && T+=("$p"); done < <(python3 -I -c 'import json,sys;[print(p) for p in json.load(open(sys.argv[1]+"/stage.json"))["bases"] if "🎫" not in p and p.endswith((".ts",".tsx"))]' "$S")
echo "tests ${#T[@]}, code ${#C[@]}"; [ ${#T[@]} -gt 0 ] || exit 101
python3 -I "$(dirname "$0")/banned-check.py" "${T[@]}" || exit 75
nice -n 15 repo stage test "$S" --language en -- "${T[@]}"; a=$?; echo "== m22 tests exit $a $(date +%T)"
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
nice -n 15 repo stage test "$S" --language en -- "$L/🏗️build/🗂️suites/🧪️tests/🟦️.ts" "$L/⚡️caching/🗂️suites/🧪️tests/🟦️.ts"; s=$?; echo "== m22 suite laws exit $s $(date +%T)"
nice -n 15 repo stage typecheck "$S" --language en -- "${C[@]}"; b=$?; echo "== m22 types exit $b $(date +%T)"
[ $a -eq 0 ] && [ $b -eq 0 ] && [ $s -eq 0 ]
