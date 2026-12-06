#!/bin/sh
# oracle facet of the EN cases still open: reruns of EN 1991/1992 first, then EN 1993 to EN 1999
cd /Users/ueli/Documents/semio
D=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"; G="$D/🗑️generated"
N="✏️s/🔌️plugins/📕️norm/🗿️artifacts"; S="🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests"
run() { s=$1; c=$2; level=quick; case "$c" in *mutate*) level=exhaustive;; esac
  n="o2-$(echo $s$c | tr -cd 'a-z0-9')"; "$D/run-norm-case.sh" $level oracle "$s" "$c" "$n"
  echo "$s $c $level $(grep '^\[test\]' $G/$n.out | head -1)" >> "$G/o2-summary.txt"; }
run 🏋️en1991 🏋️en1991-catalogue; run 🏋️en1991 🚦️check-outcome-en1991-1
run 🏛️en1992 🎯️oracle-comparison-en1992-1; run 🏛️en1992 📇️en1992-catalogue; run 🏛️en1992 🚦️check-outcome-en1992-1
for s in 🔩️en1993 🧩️en1994 🪵️en1995 🪨️en1996 🌍️en1997 🫨️en1998 🪶️en1999; do
  for f in $N/$s/$S/*/🥒️.feature; do c=$(basename $(dirname $f))
    case "$c" in 🔮️cross-checks|🎬️scene*|🧫️fixtures|🧬️schema*|↩️round-trip-en1993-1|🌐️storey|🎯️oracle-comparison-en1993-1) continue;; esac
    run $s $c; done; done
echo ALLDONE >> "$G/o2-summary.txt"
