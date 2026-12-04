#!/bin/sh
# runs the Python oracle facet of every triad case of the Eurocode standards, one process per case
cd /Users/ueli/Documents/semio
D=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"
N="✏️s/🔌️plugins/📕️norm/🗿️artifacts"
for s in ⚖️en1990 🏋️en1991 🏛️en1992 🔩️en1993 🧩️en1994 🪵️en1995 🪨️en1996 🌍️en1997 🫨️en1998 🪶️en1999; do
  for f in $N/$s/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/*/🥒️.feature; do
    c=$(basename $(dirname $f))
    case "$c" in 🔮️cross-checks|🎬️scene*|🧫️fixtures|🧬️schema*) continue;; esac
    level=quick; case "$c" in *mutate*) level=exhaustive;; esac
    n="en-$(echo $s$c | tr -cd 'a-z0-9')"
    "$D/run-norm-case.sh" $level oracle "$s" "$c" "$n"
    echo "$s $c $level $n $(grep '^\[test\]' $D/🗑️generated/$n.out | head -1)" >> $D/🗑️generated/en-oracle-summary.txt
  done
done
echo ALLDONE >> $D/🗑️generated/en-oracle-summary.txt
