#!/bin/zsh
# usage: pt11-retry.sh <prefix> ; builds both crates, retrying while a peer's concurrent edit breaks the tree (tests-05* sources)
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
for n in 1 2 3 4 5 6 7 8; do
  "$T/pt11-gated.sh" "$T/🗑️generated/$1-$n.log" test -p semio-plugin-tests-09-2 -p semio-plugin-tests-11-2 --no-run -j 2
  grep -q "gated-done\] exit=0" "$T/🗑️generated/$1-$n.log" && { echo "built $n" > "$T/🗑️generated/$1-result.txt"; exit 0; }
  sleep 90
done
echo failed > "$T/🗑️generated/$1-result.txt"
