#!/usr/bin/env bash
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
for x in "$@"; do
  for attempt in 1 2 3 4 5 6; do
    L="$T/🗑️generated/ext-exhaustive-$x.log"
    repo capacity run --memory=2048 -- repo cargo --store=shared --configuration=prototype -- test -p semio-s-plugin-process-$x > "$L" 2>&1
    code=$?
    echo "exit $code" >> "$L"
    [ $code -eq 0 ] && break
    grep -a -q "^test result: FAILED\|plugin-process-$x\|process/.*extensions" "$L" && grep -a -q "^error.*could not compile \`semio-s-plugin-process\|^test result: FAILED" "$L" && break
    sleep 300
  done
done
