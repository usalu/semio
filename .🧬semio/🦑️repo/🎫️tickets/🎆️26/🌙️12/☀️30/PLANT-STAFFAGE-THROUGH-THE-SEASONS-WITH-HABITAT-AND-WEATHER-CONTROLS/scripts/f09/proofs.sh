#!/bin/bash
# 🧾️ proofs.sh <letters ABC> <check|no-check> <asset…>: the contact sheets of several plants in one hold of a proof slot (same slots and same central pass as T/proof.sh, one plant after the other), so a row of small plants queues once.
T="$(cd "$(dirname "$0")/../.." && pwd)"; root=/private/tmp/claude-501/s/257783524748/scratchpad/proof-slots; mkdir -p "$root"
letters="$1"; mode="$2"; shift 2
while :; do
  for i in 1 2 3; do
    d="$root/$i"
    if mkdir "$d" 2>/dev/null; then echo $$ > "$d/pid"; trap 'rm -r "${d:?}"' EXIT; "$T/scripts/render/pass.sh" "$letters" "$mode" "$@"; for a in "$@"; do echo "== $a"; grep -v " ms, " "$T/🗑️generated/proof/$a.txt"; done; exit 0; fi
    p=$(cat "$d/pid" 2>/dev/null); [ -n "$p" ] && ! kill -0 "$p" 2>/dev/null && rm -r "${d:?}"
  done
  sleep 2
done
