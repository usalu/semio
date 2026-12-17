#!/bin/bash
# usage: arev34-diff.sh <flattened-merge-name-or-index>
cd /home/deck/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END"
ls "$T/🗑️generated/arev33-conflicts/" | sed 's/\.merge$//' > /tmp/claude-1000/idx.txt 2>/dev/null
f=$(ls "$T/🗑️generated/arev33-conflicts/" | sed 's/\.merge$//' | sed -n "${1}p")
p=$(echo "$f" | sed 's/__/\//g')
echo "### $1 $p"
for d in $(ls -d .cache/f/lost/newer-code-20261215*); do [ -f "$d/$p" ] && n="$d/$p"; done
echo "newest: $n"
diff "$n" "$p" | cut -c1-${2:-700}
