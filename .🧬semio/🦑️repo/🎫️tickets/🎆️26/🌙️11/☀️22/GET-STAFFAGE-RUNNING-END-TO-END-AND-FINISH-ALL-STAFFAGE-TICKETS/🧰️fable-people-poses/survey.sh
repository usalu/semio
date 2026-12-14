#!/bin/zsh
# 🔭️ `measure.ts --poses` of the silhouette guard (every non-key pose at every authored scale) for catalog assets as they are: survey.sh <label> <id>… deals the ids to three workers, each of which measures its ids one after the other inside one capacity grant (MEMORY=<MB>, 700 by default) and writes `$G/<label>/<id>.txt` headed by the digest of the file; an id that already has a finished measure is skipped, and a worker whose grant ended early asks again, at most five times.
source "${0:A:h}/env.sh"
l="$1"; shift; mkdir -p "$G/$l"
done_() { grep -q '^exit [01]$' "$G/$l/$1.txt" 2> /dev/null }
if [[ "${INSIDE:-}" == 1 ]]; then
  for a in "$@"; do
    done_ "$a" && continue
    f="$(ls "$C"/*/"$a"/🔣️.json)"; o="$G/$l/$a.txt"
    { echo "sha-256 $(shasum -a 256 < "$f" | cut -c1-16)"; (cd "$S/📦️packages/🟦️typescript" && timeout 2400 "$B" "$P" --poses "$a"); echo "exit $?" } > "$o" 2>&1
    echo "$a: PASS $(grep -c ' PASS$' "$o") FAIL $(grep -c ' FAIL$' "$o") $(tail -1 "$o")"
  done
  exit 0
fi
worker() { for try in 1 2 3 4 5; do left=(); for a in "$@"; do done_ "$a" || left+=("$a"); done; (( ${#left} == 0 )) && break; (cd "$R" && INSIDE=1 repo capacity run --memory=${MEMORY:-700} --language=en -- zsh "$K/survey.sh" "$l" "${left[@]}" 2>&1 | grep -v '^\[capacity\]\|^Run \|^Queued\|^Waiting\|^\[tools\]'); done }
w1=(); w2=(); w3=(); i=0
for a in "$@"; do case $(( i++ % 3 )) in 0) w1+=("$a");; 1) w2+=("$a");; 2) w3+=("$a");; esac; done
(( ${#w1} )) && worker "${w1[@]}" &
(( ${#w2} )) && worker "${w2[@]}" &
(( ${#w3} )) && worker "${w3[@]}" &
wait
