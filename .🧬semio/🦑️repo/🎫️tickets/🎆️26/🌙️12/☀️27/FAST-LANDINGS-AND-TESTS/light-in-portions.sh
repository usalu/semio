#!/bin/sh
# 🍰️ A long list of test files through parallel-stage-test.sh, at most 20 files per turn; the turn is given back in between. Files that passed in an OFFICIAL portion of the same stage text are not repeated. Usage: sh light-in-portions.sh <stage name> <file with one test path per line> <log>
S="$1"; L="$2"; O="$3"; O="$(cd "$(dirname "$O")" && pwd -P)/$(basename "$O")"; T="$(cd "$(dirname "$0")/.." && pwd -P)"; L="$(cd "$(dirname "$L")" && pwd -P)/$(basename "$L")"; cd "${T%/.🧬semio/*}" || exit 9
now() { (cd "$HOME/.local/share/semio/$S/tree" && find . -type f ! -name '._*' -exec shasum -a 256 {} + | sort | shasum -a 256 | cut -c1-16); }
text=$(now); worst=0; n=0; total=$(grep -c . "$L"); from=1
while [ "$from" -le "$total" ]; do
 set --; k=0; while IFS= read -r f; do k=$((k+1)); [ "$k" -ge "$from" ] && [ "$k" -lt $((from+20)) ] && { grep -qxF "$text $f" "$O.passed" 2>/dev/null || set -- "$@" "$f"; }; done < "$L"; from=$((from+20)); n=$((n+1)); [ "$#" -eq 0 ] && continue
 [ "$(now)" = "$text" ] || { echo "STOP: the stage changed" | tee -a "$O"; exit 8; }
 sh "$T/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/parallel-stage-test.sh" "$S" "$@" > "$O.$n" 2>&1; e=$?; [ "$e" -gt "$worst" ] && worst=$e; cat "$O.$n" >> "$O"
 if grep -q '^OFFICIAL yes' "$O.$n"; then for f in "$@"; do echo "$text $f" >> "$O.passed"; done; fi; echo "portion $n: $# files, exit $e, $(grep '^OFFICIAL' "$O.$n" || tail -1 "$O.$n") $(date +%T)"
done; echo "all portions done, text $text, worst exit $worst"; exit "$worst"
