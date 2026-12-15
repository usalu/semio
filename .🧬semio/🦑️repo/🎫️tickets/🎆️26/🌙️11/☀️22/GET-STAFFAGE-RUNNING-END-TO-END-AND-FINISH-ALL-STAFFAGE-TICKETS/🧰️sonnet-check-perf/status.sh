#!/bin/sh
G="$1/catalog"
for c in houses humans objects components machinery vehicles vegetation; do
  f="$G/$c.txt"; [ -f "$f" ] || { echo "$c: not started"; continue; }
  echo "$c: $(grep -c '^[✓✗]' "$f") done, $(grep -c '^✗' "$f") failed $(grep '^exit' "$f")"
done
