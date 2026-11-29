#!/bin/zsh
# 🔁️ Rounds of look and merge for people inside the grant of its caller: round.sh <rounds> <id>… repeats per person at most <rounds> times: trial copy from the recipe (`look.sh try`), and while a distance check is above 75 % of its limit, `cover.ts` for what the clusters name and `auto.py` to merge it into the recipe; it stops when nothing is tight or the recipe no longer grows. `sleeping-person` merges with `baffles.py` (share 0.5) instead. A person without a recipe starts from the clusters of `$GEN/where-before` and `$GEN/cover-before`. The log of a person is `$GEN/round/<id>.txt`.
source "${0:A:h}/env.sh"
n="$1"; shift; mkdir -p "$GEN/round" "$GEN/cover-try"
for a in "$@"; do
  o="$GEN/round/$a.txt"; echo "== $(date +%H:%M) $a" >> "$o"
  if [[ ! -s "$FB/people/$a.json" ]]; then
    [[ -s "$GEN/cover-before/$a.txt" ]] || zsh "$FB/cover.sh" before 0.7 "$a"
    rm -f "$GEN/try/$a.json"; python3 "$FB/auto.py" "$GEN/where-before" "$GEN/cover-before/$a.txt" "$a" 0.7 >> "$o" 2>&1
  fi
  [[ -s "$FB/people/$a.json" ]] || { echo "$a: no recipe" | tee -a "$o"; continue; }
  for k in $(seq 1 "$n"); do
    zsh "$FB/look.sh" try "$a" >> "$o" 2>&1
    grep -E " 1:[0-9]+ bbox | gate:" "$GEN/try/guard-$a.txt" >> "$o"; grep "by hand" "$GEN/try/$a.tool.txt" | sort -u | sed 's/^/  /' >> "$o"
    grep -q "tight: 0 distance" "$GEN/try/guard-$a.txt" && break
    [[ "$k" == "$n" ]] && break
    if [[ "$a" == sleeping-person ]]; then
      h="$(shasum < "$FB/people/$a.json")"; python3 "$FB/baffles.py" "$GEN/try" 0.5 >> "$o" 2>&1
      [[ "$h" == "$(shasum < "$FB/people/$a.json")" ]] && break; continue
    fi
    zsh "$FB/cover.sh" try 0.7 "$a"
    python3 "$FB/auto.py" "$GEN/try" "$GEN/cover-try/$a.txt" "$a" 0.7 | tee "$GEN/round/$a.last" >> "$o" 2>&1
    grep -q "recipe grew" "$GEN/round/$a.last" || break
  done
  echo "$a: $(grep -E 'silhouette:|validate:|sweep:|tight:' "$GEN/try/guard-$a.txt" | cut -d' ' -f2- | tr '\n' ';')"
done
