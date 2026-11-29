#!/bin/zsh
# ❓️ Point questions inside the grant of its caller: ask.sh <file> runs `🧰️finish/at.ts` for every line `<id> <scale> <view> <x> <y> [margin]` of the file (an id with the prefix `try:` is the trial copy `$GEN/try/<id>.json`) and writes the answers, cut to 230 columns, to `$GEN/ask/<file name>.txt`.
source "${0:A:h}/env.sh"
mkdir -p "$GEN/ask"; o="$GEN/ask/${1:t}.txt"; : > "$o"
grep -v '^#' "$FB/$1" | while read -r a rest; do
  [[ -n "$a" ]] || continue
  src="$a"; [[ "$a" == try:* ]] && src="$GEN/try/${a#try:}.json"
  echo "== $a $rest" >> "$o"
  zsh "$FB/run.sh" "$F/at.ts" "$src" ${=rest} 2>&1 | sed -E 's/"(tone|region|hatch|material)":[^,}]*,?//g' | cut -c1-230 >> "$o"
done
