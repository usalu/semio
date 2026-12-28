#!/usr/bin/env bash
# Runs every test file of the TSX loader stage, one `repo stage test` each in the warm overlay of live plus stage, then one staged promotion of the sealed front door by that overlay into a store of its own. A failing step does not stop the others; the exit code is the number of red steps.
set -uo pipefail
export SEMIO_REPO_SELF_REINSTALL=off
T="$(cd "$(dirname "$0")" && pwd)"
LIVE=/Users/ueli/Documents/semio
S="$HOME/.local/share/semio/tsx-loader-stage"
P="$HOME/.local/share/semio/tsx-loader-proof"
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library'
A="$L/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers"
C="$L/🏗️build/📥️source/🔏️closure"
cd "$LIVE" || exit 100
BUN="$(bun -e 'console.log(process.execPath)')"
red=()
for file in \
 "$A/🧭️sites/🧪️tests/🟦️.ts" \
 "$A/🧭️sites/🧪️tests/🚪️entry-sites/🟦️.ts" \
 "$A/🧪️tests/🚪️entry-sites/🟦️.ts" \
 "$A/🧪️tests/🗂️site-rows/🟦️.ts" \
 "$A/📦️snapshot/🧪️tests/🟦️.ts" \
 "$C/🧪️tests/🧠️module-meta/🟦️.ts" \
 "$C/🧪️tests/🎟️loader-bound/🟦️.ts"
do
 echo "== $file"
 nice -n 15 repo stage test "$S" --language en -- "$file" || red+=("$file")
done
echo "== staged promotion"
rm -rf "$P"
overlay="$(nice -n 15 repo stage test "$S" --language en --json -- "$A/🧭️sites/🧪️tests/🚪️entry-sites/🟦️.ts" | python3 -I -c 'import json,sys; text=sys.stdin.read(); print(json.JSONDecoder().raw_decode(text[text.index("{"):])[0]["overlay"])')"
if [ -n "$overlay" ] && [ -d "$overlay" ]; then
 ( cd "$overlay" && nice -n 15 "$BUN" "$T/tsx-loader-proof.ts" "$overlay" "$P/store" "$LIVE" ) || red+=("staged promotion")
else
 red+=("no overlay path")
fi
echo "== red steps: ${#red[@]}"
[ ${#red[@]} -eq 0 ] || printf '%s\n' "${red[@]}"
exit ${#red[@]}
