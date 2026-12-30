#!/bin/sh
# Infers one project's input groups with a memory and time limit. $1 project folder, $2 output file, $3 log.
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | tail -1)
env -u CLAUDECODE $BUN "$(dirname "$0")/producer-inputs.ts" "$1" "$2" </dev/null >"$3" 2>&1 &
p=$!; s=$(date +%s); max=0
while kill -0 $p 2>/dev/null; do sleep 1; r=$(ps -o rss= -p $p | tr -d ' '); [ "${r:-0}" -gt $max ] && max=$r; [ "${r:-0}" -gt 1800000 ] && { kill $p; echo "killed on memory"; break; }; [ $(($(date +%s)-s)) -gt 400 ] && { kill $p; echo "killed on time"; break; }; done
echo "elapsed $(($(date +%s)-s)) s, peak rss $((max/1024)) MB"
