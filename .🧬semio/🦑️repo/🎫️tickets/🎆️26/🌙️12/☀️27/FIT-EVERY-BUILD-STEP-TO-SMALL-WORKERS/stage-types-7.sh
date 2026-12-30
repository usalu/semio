#!/bin/zsh
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
export BOUNDED_NO_WRITE="$HOME/Documents/semio" BOUNDED_WRITE_STILL="$HOME/Documents/semio/.cache"
# ⚖️ stage-types-7.sh <stage name> [files per part, default 64]: the types of one stage with TypeScript 7.0.2, live as baseline, new errors only; changed files and the files that import them. Books its memory (TYPES7_MEMORY, default 1900 MB; two files alone need about 1600) and tells the compiler to clean up above TYPES7_HEAP (default 1050 MB). Answers exit 0 (no new error), 1 (new errors), 2 (the check failed, no verdict).
# TYPES7_IMPORTERS=no checks only the changed files. TYPES7_TOOL=new renews the copy of the compiler's module from typecheck-native-stage.
T=${0:A:h}; R=$HOME/Documents/semio; S=$HOME/.local/share/semio; M=$S/bounded-mirrors; name=$1; per=${2:-64}; stage=$S/$name; B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'
[ -f "$stage/stage.json" ] || { echo "no such stage: $name"; exit 2; }
cd "$R" || exit 2; BUN=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
if [ "$TYPES7_TOOL" = new ] || [ ! -d "$M/types7-tool" ]; then "$T/no-write-to-live.sh" python3 -I "$T/trial-59-41/trial-mirror.py" "$S/typecheck-native-stage" "$M/types7-tool" "$B/🔬️typecheck/🟦️.ts" || exit 2; fi
list=$(mktemp "$T/🗑️generated/types7.XXXXXX"); trap 'rm -f "$list" "$list.known" "$list.plan" "$list.why"' EXIT
(cd "$stage/tree" && find . -type f ! -name '._*' | sed 's#^\./##') | while read -r f; do [ -f "$R/$f" ] && echo "$f" >> "$list.known"; case "$f" in *.d.ts|*.d.mts) ;; *.ts|*.tsx|*.mts) echo "$f" >> "$list";; esac; done
if [ "$TYPES7_IMPORTERS" != no ] && [ -s "$list.known" ]; then
 grep -E '\.json$' "$list.known" | while read -r f; do for d in "$(dirname "$f")" "$(dirname "$(dirname "$f")")"; do find "$d" -maxdepth 1 -type f \( -name '*.ts' -o -name '*.tsx' -o -name '*.mts' \) -exec grep -lF "$(basename "$f")" {} + < /dev/null; done; done | grep -vE '\.d\.m?ts$' >> "$list"
 known=("${(@f)$(grep -E '\.(ts|tsx|mts|mjs)$' "$list.known")}"); if [ -n "$known[1]" ]; then
  repo typecheck --dry-run --language=en -- $known > "$list.plan" 2> "$list.why" || { echo "THE CHECK ITSELF FAILED: the list of importers could not be read: $(grep -v '^Run' "$list.why" | head -2)"; exit 2; }
  sed -nE 's/^(importer|touched)  //p' "$list.plan" | grep -E '\.(ts|tsx|mts)$' | grep -vE '\.d\.m?ts$' >> "$list"; fi; fi
sort -u -o "$list" "$list"; [ -s "$list" ] || { echo "the stage changes no TypeScript"; exit 0; }
echo "$name: $(wc -l < "$list" | tr -d ' ') files"
files=("${(@f)$(cat "$list")}"); "$T/no-write-to-live.sh" python3 -I "$T/trial-59-41/trial-mirror.py" "$stage" "$M/types7-$name" $files || exit 2
before="$M/types7-before-$name"; state=$("$T/no-write-to-live.sh" python3 -I "$T/types7-before.py" "$stage" "$before.stage") || exit 2
if [ "$state" = landed ]; then echo "the stage is live already: the baseline is live with the texts from before it"; new=("${(@f)$(cat "$before.stage/new.txt")}"); "$T/no-write-to-live.sh" python3 -I "$T/trial-59-41/trial-mirror.py" "$before.stage" "$before" $files $new > /dev/null || exit 2; "$T/no-write-to-live.sh" python3 -I "$T/remove-inside.py" "$before" "$before.stage/new.txt" || exit 2; export TYPES7_BASELINE="$before"; fi
export GOMEMLIMIT="${TYPES7_HEAP:-1050}MiB"
python3 -I "$T/../FAST-LANDINGS-AND-TESTS/bounded.py" --memory="${TYPES7_MEMORY:-1900}" --minutes=20 -- "$BUN" "$T/stage-types-7.ts" "$M/types7-tool" "$M/types7-$name" "$list" "$per"; code=$?
"$T/no-write-to-live.sh" rm -rf "${M:?}/types7-${name:?}" "${before:?}" "$before.stage"; exit $code
