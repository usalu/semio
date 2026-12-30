# Usage: sh merge/live-lib-each.sh <plugin…>  runs the live lib tests one plugin at a time, never starting below 14 GB of free disk
N="$(cd "$(dirname "$0")/.." && pwd)"
for x in "$@"; do
  while [ "$(df -m /System/Volumes/Data | awk 'NR==2{print $4}')" -lt 14336 ]; do echo "waiting for disk before $x"; sleep 60; done
  echo "start $x $(date +%H:%M)"
  ( cd "$N" && PLUGINS="$x" SEMIO_NORM_DESCRIPTOR_OUTPUT="$N/🗑️generated/live-descriptors" sh check.sh "$N/🗑️generated/live-lib-$x.txt" test --lib --no-fail-fast -- --test-threads=1 )
  echo "end $x $(date +%H:%M) $(tail -1 "$N/🗑️generated/live-lib-$x.txt")"
  grep -E "^test result|^error: could not compile|No space" "$N/🗑️generated/live-lib-$x.txt" | cut -c1-200 | head -20
done
