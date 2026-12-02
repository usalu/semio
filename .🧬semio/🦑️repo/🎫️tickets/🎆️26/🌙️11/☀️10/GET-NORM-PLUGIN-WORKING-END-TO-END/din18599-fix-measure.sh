#!/usr/bin/env bash
D="$(cd "$(dirname "$0")" && pwd)"
G="$D/🗑️generated/din18599-fix"
W="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599"
mkdir -p "$G"
python3 "$D/din18599-fix-sampler.py" "$G/peaks.txt" & S=$!
cd "$W"
for t in "$@"; do
  n="${t//[^a-z]/_}"
  for a in 1 2 3 4 5 6 7 8 9 10; do
    repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --offline --locked -p semio-s-artifact-norm-din18599-editor --no-run $t > "$G/m-$n.out" 2> "$G/m-$n.err"
    rc=$?
    if [ $rc -ne 0 ] && ! grep -q 'could not compile\|warden\|^error' "$G/m-$n.err"; then sleep 90; else break; fi
  done
  echo "$t exit $rc" >> "$G/measure.rc"
  cp "$G/peaks.txt" "$G/peaks-$n.txt" 2>/dev/null
done
kill $S
