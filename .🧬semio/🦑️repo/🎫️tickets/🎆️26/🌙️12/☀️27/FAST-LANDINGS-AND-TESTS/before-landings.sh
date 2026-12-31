#!/bin/sh
# ⏪️ Runs one test file on live with the given landings taken back (their saved old texts, newest landing first), in a light copy; changes nothing on live. Two of them at most at a time. Usage: sh before-landings.sh <name of the run> <test file> <rollback folder>...
T="$(cd "$(dirname "$0")/.." && pwd -P)"; H="$HOME/.local/share/semio"; X="$H/before-landings/$1"; F="$2"; shift 2; cd "${T%/.🧬semio/*}" || exit 9
G="$T/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/no-write-to-live.sh"; [ -e "$X" ] && { echo "exists: $X"; exit 9; }; mkdir -p "$X/old"
for r in "$@"; do (cd "$H/$r" && find . -type f ! -name rollback.json | cpio -pdmu "$X/old" 2>/dev/null); done
sh "$G" python3 -I "$T/FAST-LANDINGS-AND-TESTS/mirror-clone.py" "$X/m" "$X/old" "🧰️framework/🔨️modules/🏃️process" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library" || exit 6
export SEMIO_REPO_SELF_REINSTALL=off BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 NO_COLOR=1
repo capacity run --memory=512 -- sh "$G" sh -c 'cd "$1" && shift && exec timeout 90 nice /Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun test "$@"' sh "$X/m" "./$F" > "$X/log" 2>&1; e=$?
echo "$(basename "$X") | exit $e | $(grep -E '^ *[0-9]+ (pass|fail)' "$X/log" | tr -s ' \n' ' ') | $(grep -m1 -E '^error:' "$X/log" | cut -c1-120)"; exit $e
