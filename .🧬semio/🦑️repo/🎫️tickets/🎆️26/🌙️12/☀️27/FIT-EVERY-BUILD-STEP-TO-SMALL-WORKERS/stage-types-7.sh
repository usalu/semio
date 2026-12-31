#!/bin/zsh
# ✅ The ordinary way for the types of a stage (main session, 30 December, 23:05), when it ends with exit 0 and its LOADED line says: 0 of them live's, 0 seen twice, 0 not found. From 21:3x to 22:36 it read thousands of files from live as well; results of that time do not count. A joint check with the official compiler follows for every batch; a stage that changes exported types waits for it.
# ♻️ One type check at a time on this machine: all of them use one lasting copy (bounded-mirrors/turn-8), brought up to date by turn-mirror.py instead of laid anew.
if [ -z "$TYPES7_ALONE" ] && [ -z "$TYPES7_LIST_ONLY" ]; then export TYPES7_ALONE=1; exec python3 -I "${0:A:h}/types-turn.py" "$1" /bin/zsh "$0" "$@"; fi
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
export BOUNDED_NO_WRITE="$HOME/Documents/semio" BOUNDED_WRITE_STILL="$HOME/Documents/semio/.cache"
# ⚖️ stage-types-7.sh <stage name> [files per part, default 64]: the types of one stage with TypeScript 7.0.2, live as baseline, new errors only; changed files and the files that import them. Books its memory (TYPES7_MEMORY, default 1900 MB; two files alone need about 1600) and tells the compiler to clean up above TYPES7_HEAP (default 1050 MB). Answers exit 0 (no new error), 1 (new errors), 2 (the check failed, no verdict).
# Why 7.0.2 and not the official 5.9.3: memory first, then speed. The whole light front with its importers (424 files) peaked at 2,377 MB here; the official check books 3,704 MB, more than fits beside the slot. The price: 7.0.2 stays silent about some errors of 5.9.3, so far seen in `expect(...).toBe/toEqual` lines (2 of 27); the joint check of every batch catches those (main session, 30 December, 23:05).
# TYPES7_IMPORTERS=no checks only the changed files. TYPES7_ONLY=<file with one path per line> checks exactly these files instead, with the stage's texts laid. TYPES7_TOOL=new renews the copy of the compiler's module from typecheck-native-stage.
T=${0:A:h}; R=$HOME/Documents/semio; S=$HOME/.local/share/semio; M=$S/bounded-mirrors; name=$1; per=${2:-64}; stage=$S/$name; B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'
[ -f "$stage/stage.json" ] || { echo "no such stage: $name"; exit 2; }
cd "$R" || exit 2; BUN=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
if [ "$TYPES7_TOOL" = new ] || [ ! -d "$M/types7-tool" ]; then "$T/no-write-to-live.sh" python3 -I "$T/trial-59-41/trial-mirror.py" "$S/typecheck-native-stage" "$M/types7-tool" "$B/🔬️typecheck/🟦️.ts" || exit 2; fi
list=$(mktemp "$T/🗑️generated/types7.XXXXXX"); trap 'rm -f "$list" "$list.known" "$list.plan" "$list.why"' EXIT
(cd "$stage/tree" && find . -type f ! -name '._*' | sed 's#^\./##') | while read -r f; do [ -f "$R/$f" ] && echo "$f" >> "$list.known"; case "$f" in *.d.ts|*.d.mts) ;; *.ts|*.tsx|*.mts) echo "$f" >> "$list";; esac; done
if [ -n "$TYPES7_ONLY" ]; then grep . "$TYPES7_ONLY" > "$list" || { echo "TYPES7_ONLY names no file"; exit 2; }; while IFS= read -r f; do [ -f "$R/$f" ] || [ -f "$stage/tree/$f" ] || { echo "TYPES7_ONLY names a file that does not exist: $f"; exit 2; }; done < "$list"
elif [ "$TYPES7_IMPORTERS" != no ] && [ -s "$list.known" ]; then
 grep -E '\.json$' "$list.known" | while read -r f; do for d in "$(dirname "$f")" "$(dirname "$(dirname "$f")")"; do find "$d" -maxdepth 1 -type f \( -name '*.ts' -o -name '*.tsx' -o -name '*.mts' \) -exec grep -lF "$(basename "$f")" {} + < /dev/null; done; done | grep -vE '\.d\.m?ts$' >> "$list"
 known=("${(@f)$(grep -E '\.(ts|tsx|mts|mjs)$' "$list.known")}"); if [ -n "$known[1]" ]; then
  repo typecheck --dry-run --language=en -- $known > "$list.plan" 2> "$list.why" || { echo "THE CHECK ITSELF FAILED: the list of importers could not be read: $(grep -v '^Run' "$list.why" | head -2)"; exit 2; }
  sed -nE 's/^(importer|touched)  //p' "$list.plan" | grep -E '\.(ts|tsx|mts)$' | grep -vE '\.d\.m?ts$' >> "$list"; fi; fi
sort -u -o "$list" "$list"; [ -s "$list" ] || { echo "the stage changes no TypeScript"; exit 0; }
if [ -n "$TYPES7_LIST_ONLY" ]; then cp "$list" "$TYPES7_LIST_ONLY"; echo "$name: $(wc -l < "$list" | tr -d ' ') files would be judged"; exit 0; fi  # 📋️ only the list, no place in the line, no copy
if [ -s "$TYPES7_FIRST" ]; then python3 -I -c 'import sys;f=[l.strip() for l in open(sys.argv[1],encoding="utf8")];a=[l.strip() for l in open(sys.argv[2],encoding="utf8") if l.strip()];s=set(a);first=list(dict.fromkeys(x for x in f if x));g=set(first);open(sys.argv[2],"w",encoding="utf8").write("\n".join(first+[x for x in a if x not in g])+"\n");print(len(first),"files are judged first")' "$TYPES7_FIRST" "$list"; fi  # 🥇️ files whose verdict is needed before the rest; one that the list of importers left out is judged as well
cp "$list" "$S/hub-slots/types7-list-$name.txt"
echo "$name: $(wc -l < "$list" | tr -d ' ') files"
told=; while pgrep -f "turn-mirror.py .*bounded-mirrors/${TYPES7_COPY:-turn-8}( |\$)" >/dev/null; do [ -n "$told" ] || echo "waits: a copier of an ended check still works in this copy"; told=1; sleep 1; done  # 🧍️ two copiers in one copy would spoil it; the one that ends well also leaves its record (31 December, 05:14)
files=("${(@f)$(cat "$list")}"); "$T/no-write-to-live.sh" python3 -I "$T/turn-mirror.py" "$stage" "$M/${TYPES7_COPY:-turn-8}" $files || exit 2
"$T/no-write-to-live.sh" python3 -I "$T/own-packages.py" "$M/${TYPES7_COPY:-turn-8}" || exit 2
before="$M/types7-before-$name"; state=$("$T/no-write-to-live.sh" python3 -I "$T/types7-before.py" "$stage" "$before.stage") || exit 2
if [ "$state" = landed ]; then echo "the stage is live already: the baseline is live with the texts from before it"; new=("${(@f)$(cat "$before.stage/new.txt")}"); "$T/no-write-to-live.sh" python3 -I "$T/trial-59-41/trial-mirror.py" "$before.stage" "$before" $files $new > /dev/null || exit 2; "$T/no-write-to-live.sh" python3 -I "$T/own-packages.py" "$before" || exit 2; "$T/no-write-to-live.sh" python3 -I "$T/remove-inside.py" "$before" "$before.stage/new.txt" || exit 2; export TYPES7_BASELINE="$before"; fi
export TYPES7_CHANGED="$(cd "$stage/tree" && find . -type f ! -name '._*' | sed 's#^\./##')"
minutes=${TYPES7_MINUTES:-$(( 15 + 8 * ( ($(wc -l < "$list") + per - 1) / per ) ))}  # ⏱️ by the number of parts: with a fixed 20 minutes a check of nine parts was ended after part 4 (31 December, 04:53; a part took up to 357 s under load)
export GOMEMLIMIT="${TYPES7_HEAP:-1050}MiB"
python3 -I "$T/../FAST-LANDINGS-AND-TESTS/bounded.py" --memory="${TYPES7_MEMORY:-1900}" --minutes="$minutes" -- "$BUN" "$T/stage-types-7.ts" "$M/types7-tool" "$M/${TYPES7_COPY:-turn-8}" "$list" "$per"; code=$?
[ -d "$before" ] && [ ! -L "$before" ] && mv "$before" "$M/.gone-${before##*/}-$$"; rm -rf "${before:?}.stage"; exit $code  # 🧹️ a full copy is only moved aside: clearing it takes minutes of system time, copies-cleaner.py does it at a calm hour
