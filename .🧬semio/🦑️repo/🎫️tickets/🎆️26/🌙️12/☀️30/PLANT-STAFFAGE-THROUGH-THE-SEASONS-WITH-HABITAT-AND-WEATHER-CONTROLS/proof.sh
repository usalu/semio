#!/bin/bash
# 🧾️ proof.sh <letters ABC> <check|no-check> <asset>: the contact sheets of one plant, at most three plants at a time on this machine, only while memory is calm. Sheets: T/🗑️generated/proof/<asset>-A.png …, findings <asset>.txt.
T="$(cd "$(dirname "$0")" && pwd)"; root=/private/tmp/claude-501/s/257783524748/scratchpad/proof-slots; mkdir -p "$root"
while :; do
  for i in 1 2 3; do
    d="$root/$i"
    if mkdir "$d" 2>/dev/null; then echo $$ > "$d/pid"; trap 'rm -r "${d:?}"' EXIT; "$T/scripts/render/pass.sh" "$1" "$2" "$3"; cat "$T/🗑️generated/proof/$3.txt"; exit 0; fi
    p=$(cat "$d/pid" 2>/dev/null); [ -n "$p" ] && ! kill -0 "$p" 2>/dev/null && rm -r "${d:?}"
  done
  sleep 2
done
