#!/bin/sh
D=$(dirname "$0"); G="$D/🗑️generated"
while ! grep -q ALLDONE "$G/en-oracle-summary.txt"; do sleep 60; done
for item in "🏋️en1991|🏋️en1991-catalogue" "🏋️en1991|🚦️check-outcome-en1991-1" "🏛️en1992|🎯️oracle-comparison-en1992-1" "🏛️en1992|📇️en1992-catalogue" "🏛️en1992|🚦️check-outcome-en1992-1"; do
  s=${item%%|*}; c=${item##*|}; n="rr-$(echo $s$c | tr -cd 'a-z0-9')"
  "$D/run-norm-case.sh" quick oracle "$s" "$c" "$n"
  echo "$s $c $(grep '^\[test\]' $G/$n.out | head -1)" >> "$G/rerun-summary.txt"
done
echo RERUNDONE >> "$G/rerun-summary.txt"
