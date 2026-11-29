#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
for n in 1 2 3 4 5 6 7 8 9 10; do
  PT13_TIMEOUT=3000 "$T/pt13-gated.sh" "$T/🗑️generated/$1-$n.log" test -p semio-plugin-tests-09-2 -p semio-plugin-tests-11-2 --no-run -j 2
  grep -q "gated-done\] exit=0" "$T/🗑️generated/$1-$n.log" && { echo "built $n" > "$T/🗑️generated/$1-result.txt"; exit 0; }
  sleep 60
done
echo failed > "$T/🗑️generated/$1-result.txt"
