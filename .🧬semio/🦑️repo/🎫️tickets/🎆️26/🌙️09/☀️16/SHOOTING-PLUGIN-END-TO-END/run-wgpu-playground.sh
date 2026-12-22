#!/bin/sh
# 🎥️ Serves the Shooting WGPU playground and relaunches after a failure until the same first error comes back twice.
T="$(cd "$(dirname "$0")" && pwd)"
cd "$T/../../../../../../.." || exit 1
L="$T/🗑️generated/projection-wgpu.log"
last=""; same=0; n=1
while [ $n -le 12 ]; do
  python3 "$T/restart-owned-shooting.py" "$HOME/.local/bin/repo" 999999
  code=$?
  first="$(grep -aE -A1 '^error(\[E|: could not)|^RepoError' "$L" | head -2 | cut -c1-220)"
  echo "launch $n exit $code: $first"
  if [ -n "$first" ] && [ "$first" = "$last" ]; then same=$((same + 1)); else same=0; fi
  [ "$same" -ge 2 ] && exit 1
  last="$first"; n=$((n + 1)); sleep 120
done
