#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
G="$T/🗑️generated/ex"
for i in 1 2 3 4 5 6 7 8 9 10; do
  bash /c/t/ex-run.sh
  if grep -q "test result: ok" "$G/3d.log" && grep -q "test result: ok" "$G/2d.log"; then echo ok > "$G/loop-done"; exit 0; fi
  echo "attempt $i" >> "$G/loop.log"; grep -E "^error: could not compile|^error\[" "$G/3d.log" "$G/2d.log" | head -3 >> "$G/loop.log"
  sleep 240
done
echo fail > "$G/loop-done"
