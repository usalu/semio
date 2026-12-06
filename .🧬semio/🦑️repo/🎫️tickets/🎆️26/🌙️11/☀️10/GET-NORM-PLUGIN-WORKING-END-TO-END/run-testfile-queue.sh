#!/bin/sh
# capacity-granted `repo test-file` runs, started after the Rust case queue finished
D=$(dirname "$0"); G="$D/🗑️generated"; cd /Users/ueli/Documents/semio
while [ "$(wc -l < "$G/rust-queue-summary.txt" 2>/dev/null || echo 0)" -lt 5 ]; do sleep 60; done
N="✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪶️en1999/🏅️standards/🔖️1/🪆️subsets/✳️any"
for f in "$N/🧬️schema/🧪️tests/⚖️compliance/🧵️weld-runs-and-outlines/🦀️.rs" "$N/🧪️tests/🚦️check-outcome-en1999-1/🥒️.feature"; do
  n="tf-$(basename $(dirname "$f"))"
  repo capacity run --memory=2048 --cpu=1 -- repo test-file --json -- "$f" > "$G/$n.out" 2> "$G/$n.err"
  echo "$n exit $?" >> "$G/testfile-summary.txt"
done
