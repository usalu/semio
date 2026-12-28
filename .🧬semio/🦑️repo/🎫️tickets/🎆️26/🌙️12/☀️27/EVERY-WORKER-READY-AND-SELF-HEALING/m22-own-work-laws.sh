#!/usr/bin/env bash
# Suite laws with the code outside the ticket folders in m22-own-work-stage.
export SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1; cd /Users/ueli/Documents/semio || exit 100
S="$HOME/.local/share/semio/m22-own-work-stage"; T=(); C=()
while IFS= read -r p; do C+=("$p"); grep -qE 'bun:test|vitest' "$S/tree/$p" && T+=("$p"); done < <(python3 -I -c 'import json,sys;[print(p) for p in json.load(open(sys.argv[1]+"/stage.json"))["bases"] if "🎫" not in p and p.endswith((".ts",".tsx"))]' "$S")
echo "tests ${#T[@]}, code ${#C[@]}"; [ ${#T[@]} -gt 0 ] || exit 101
python3 -I "$(dirname "$0")/banned-check.py" "${T[@]}" || exit 75
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
nice -n 15 repo stage test "$S" --language en -- "$L/🏗️build/🗂️suites/🧪️tests/🟦️.ts" "$L/⚡️caching/🗂️suites/🧪️tests/🟦️.ts"; s=$?; echo "== m22 suite laws exit $s $(date +%T)"
exit $s
