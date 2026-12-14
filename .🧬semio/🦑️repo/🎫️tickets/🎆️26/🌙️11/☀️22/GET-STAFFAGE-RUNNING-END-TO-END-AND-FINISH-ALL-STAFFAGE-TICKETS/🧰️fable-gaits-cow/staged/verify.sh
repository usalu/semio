#!/bin/zsh
# verify.sh <root> <log dir> <id>:<clip>[:<sample counts>]…: dense balance probe (9, 17, 33, 65, 129, 481 times), planted-foot diagnostic and check CLI per sample count (default 9 17 33) of assets of a catalog root
here="${0:A:h}"; root="${1:A}"; log="${2:A}"; shift 2; mkdir -p "$log"
check="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts"
for spec in "$@"; do
  a="${spec%%:*}"; rest="${spec#*:}"; c="${rest%%:*}"; counts="${rest#*:}"; [[ "$counts" == "$rest" ]] && counts="9 17 33"
  f="$(ls "$root"/*/"$a"/🔣️.json)"
  zsh "$here/run.sh" 600 "$here/../probe.ts" "$f" "$c" 480 > "$log/verify-$a-probe.log" 2>&1
  echo "$a $(shasum -a 256 < "$f" | cut -c1-16) probe: $(grep 'times above' "$log/verify-$a-probe.log" | sed -E 's/.*: ([0-9]+ of [0-9]+).*/\1/' | tr '\n' ';')"
  zsh "$here/run.sh" 600 "$here/../feet.ts" "$f" "$c" 240 > "$log/verify-$a-feet.log" 2>&1
  for n in ${=counts}; do
    zsh "$here/run.sh" 1500 "$check" --catalog "$root" --asset "$a" --samples "$n" > "$log/verify-$a-check-$n.log" 2>&1
    echo "$a check --samples $n: exit $? $(grep -E '^ *(✓|✗)' "$log/verify-$a-check-$n.log" | head -3 | tr '\n' ' ' | cut -c1-300)"
  done
done
