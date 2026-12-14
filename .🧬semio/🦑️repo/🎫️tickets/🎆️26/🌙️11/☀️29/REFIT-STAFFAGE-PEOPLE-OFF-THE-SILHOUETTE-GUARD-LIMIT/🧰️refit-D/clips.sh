#!/bin/zsh
# 🧲️ The force residuals of every clip of people, one after the other inside the grant of its caller: clips.sh <samples list, e.g. "17 33"> <id|file.json>… runs `residual.ts` per clip and sample count into `$GEN/clips/<id>.txt` headed by the digest of the file and prints per person the clips with a time above the tolerance of the check CLI (none: `clean`).
source "${0:A:h}/env.sh"
mkdir -p "$GEN/clips"; counts="$1"; shift
for x in "$@"; do
  if [[ "$x" == *.json ]]; then f="$x"; a="${${x:t}%.json}-copy"; else f="$(ls "$C"/*/"$x"/🔣️.json)"; a="$x"; fi
  o="$GEN/clips/$a.txt"; echo "sha-256 $(shasum -a 256 < "$f" | cut -c1-16) samples $counts" > "$o"
  for c in $(python3 -c "import json,sys;print(' '.join(c['id'] for c in json.load(open(sys.argv[1]))['asset']['clips']))" "$f"); do for n in ${=counts}; do
    echo "## $c $n" >> "$o"; timeout 900 zsh "$A/run.sh" "$D/residual.ts" "$f" $c $n 2>&1 | grep -E "ABOVE|times above|rror" | cut -c1-300 >> "$o"
  done; done
  bad="$(grep "times above" "$o" | grep -v ": 0 of" | sed -E 's/^[^ ]+ //' | tr '\n' ';')"
  echo "$a: $(grep -c "times above" "$o") runs; ${bad:-clean}$(grep -c "rror" "$o" | grep -v '^0$' | sed 's/^/ ERRORS /')"
done
