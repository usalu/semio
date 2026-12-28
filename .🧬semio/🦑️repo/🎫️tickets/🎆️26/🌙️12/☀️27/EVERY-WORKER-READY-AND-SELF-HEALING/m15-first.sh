#!/usr/bin/env bash
# Saves the unpublished work of g1-m15 first: its sync runs unsealed since 28 December 05:40 and sends nothing. Files changed since 27 December 00:00 of any size, and a sample of the others. Reading only.
set -u
T="$(cd "$(dirname "$0")" && pwd)"; d="$HOME/.local/share/semio/m15-unpublished-rest-2026-12-28"; mkdir -p "$d"
export FLOOR_GIB=30 ORDER=0 SEMIO_REPO_SELF_REINSTALL=off RECENT_MS=1798326000000 SAMPLE=1000
for try in 1 2 3; do nice -n 10 python3 -I "$T/worker-unpublished-compare.py" g1-m15 "" "$d" '.🧬semio/🦑️repo/⚡️cache' '.🧬semio/🎓️teaching/⚡️cache' >> "$d/whole.log" 2>&1 && { echo "$(date +%T) BACKUP g1-m15 DONE: $(tail -2 "$d/whole.log" | tr '\n' ' ' | cut -c1-300)"; exit; }; sleep 30; done; echo "$(date +%T) BACKUP g1-m15 not finished"
