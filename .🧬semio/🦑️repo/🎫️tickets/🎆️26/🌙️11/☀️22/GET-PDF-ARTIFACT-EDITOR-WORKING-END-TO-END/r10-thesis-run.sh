#!/bin/sh
cd "$(dirname "$0")" || exit 1
log="🗑️generated/r10-large/thesis-law.log"
for attempt in 1 2 3 4 5 6 7 8; do
  sh native-cargo.sh test -p semio-s-artifact-stdio-pdf-pdf-snapshot-value-tests --lib -- "$@" --nocapture --test-threads=1 > "$log" 2>&1
  code=$?
  if [ "$code" -ne 0 ] && grep -aq "^error\[E0\|^error: could not compile" "$log" && ! grep -aq "^running" "$log"; then sleep 120; else break; fi
done
echo "exit=$code attempts=$attempt" >> "$log"
