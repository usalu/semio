#!/bin/bash
T="$1"; G="$T/🗑️generated"; R="$2"; cd "$R" || exit 1
for n in 3 4 5 6 7 8; do
  cp "$G/absent-now.txt" "$G/absent-now.txt.bak" 2>/dev/null
  python3 -I "$T/production/check-module-paths.py" 🧰️framework 🌎️hub ✏️s > "$G/absent-now.txt" 2>&1
  new=$(python3 -I -c 'import sys
q=set(open(sys.argv[1],encoding="utf8").read().splitlines())
u={l[7:].rstrip("\n") for l in open(sys.argv[2],encoding="utf8") if l.startswith("ABSENT ")}
print(len(u-q))' "$G/queried.txt" "$G/absent-now.txt")
  echo "round $n new=$new"; tail -n1 "$G/absent-now.txt"
  [ "$new" = "0" ] && break
  python3 -I "$G/round.py" "$G" x "$n" || break
  sed -e "s#round1-request#round${n}-request#; s#round1-peers#round${n}-peers#; s#found1#found${n}#" "$G/collect1.py" > "$G/collect$n.py"
  sed -e "s#found1#found${n}#; s#placed1#placed${n}#" "$G/place1.py" > "$G/place$n.py"
  python3 -I "$G/collect$n.py" "$G" && python3 -I "$G/place$n.py" "$G" "$R"
done
python3 -I "$T/production/check-module-paths.py" 🧰️framework 🌎️hub ✏️s > "$G/absent-final.txt" 2>&1; tail -n1 "$G/absent-final.txt"
echo LOOP-DONE
