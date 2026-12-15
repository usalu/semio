#!/bin/zsh
# ✅️ Whole-asset validation with every measured volume rule (`r3-validate.ts --file <catalog file> --volumes`) of people as they are in the catalog: validate.sh <label> <id>… deals the ids to two workers, each of which validates its ids one after the other inside one capacity grant (MEMORY=<MB>, 1000 by default) and writes `$G/<label>/<id>.txt` headed by the digest of the file; an id with a finished run for the digest of this moment is skipped, and a worker whose grant ended early asks again, at most five times. FILE=<folder> validates `<folder>/<id>.json` instead of the catalog file.
source "${0:A:h}/env.sh"
l="$1"; shift; mkdir -p "$G/$l"
file() { [[ -n "${FILE:-}" ]] && echo "$FILE/$1.json" || echo "$C/👤️humans/$1/🔣️.json" }
sha() { shasum -a 256 < "$(file $1)" | cut -c1-16 }
done_() { [[ "$(head -1 "$G/$l/$1.txt" 2> /dev/null)" == "sha-256 $(sha $1)" ]] && grep -q '^exit [01]$' "$G/$l/$1.txt" }
if [[ "${INSIDE:-}" == 1 ]]; then
  for a in "$@"; do
    done_ "$a" && continue
    o="$G/$l/$a.txt"
    { echo "sha-256 $(sha $a)"; (cd "$R3" && timeout 2400 "$B" r3-validate.ts --file "$(file $a)" --volumes ${=FLAGS:-}); echo "exit $?" } > "$o.tmp" 2>&1; mv "$o.tmp" "$o"
    echo "$a: $(grep -c '^\(SCHEMA\|ASSET\|PRINT\|VOLUMES\) ' "$o") issue(s), $(tail -2 "$o" | head -1 | cut -c1-60) $(tail -1 "$o")"
  done
  exit 0
fi
worker() { for try in 1 2 3 4 5; do left=(); for a in "$@"; do done_ "$a" || left+=("$a"); done; (( ${#left} == 0 )) && break; (cd "$R" && INSIDE=1 FILE="${FILE:-}" FLAGS="${FLAGS:-}" repo capacity run --memory=${MEMORY:-1000} --language=en -- zsh "$K/validate.sh" "$l" "${left[@]}" 2>&1 | grep -v '^\[capacity\]\|^Run \|^Queued\|^Waiting\|^\[tools\]'); done }
w1=(); w2=(); i=0
for a in "$@"; do case $(( i++ % 2 )) in 0) w1+=("$a");; 1) w2+=("$a");; esac; done
(( ${#w1} )) && worker "${w1[@]}" &
(( ${#w2} )) && worker "${w2[@]}" &
wait
