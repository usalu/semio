#!/bin/zsh
# 🤖 Lands every person whose proof line in `$G/proof/summary.txt` is clean and that is not landed yet (`land.sh`), and prints one short line per person whose proof failed and was not reported before (`$G/proof/reported.txt`).
source "${0:A:h}/env.sh"
touch "$G/proof/reported.txt" "$K/landed.txt"
grep " validate " "$G/proof/summary.txt" | while read -r line; do
  a="${line%% *}"; key="$a $(cat "$G/proof/$a.proved" 2> /dev/null)"
  grep -qxF "$key" "$G/proof/reported.txt" && continue
  if [[ "$line" == *" validate 0: 0 issue(s) VALID "* && "$line" == *" check 0 (1 ✓ 0 ✗)"* && "$line" == *" guard 0 "* ]]; then
    zsh "$K/land.sh" "$a" | cut -c1-200
  else
    echo "FAILED $a:$(echo "$line" | sed -E 's/.*( validate )/\1/' | cut -c1-150)"
  fi
  echo "$key" >> "$G/proof/reported.txt"
done
