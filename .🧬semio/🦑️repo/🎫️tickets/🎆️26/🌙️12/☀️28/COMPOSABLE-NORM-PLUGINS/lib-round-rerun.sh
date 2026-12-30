# Usage: sh lib-round-rerun.sh [pid]  waits for that process, then repeats the lib tests of energy and product-data and writes the marker lib-rounds-done
N="$(cd "$(dirname "$0")" && pwd)"
[ -z "$1" ] || while kill -0 "$1" 2>/dev/null; do sleep 10; done
for p in energy product-data; do
  log="$N/🗑️generated/live-$p-lib.txt"
  ( cd "$N" && PLUGINS="$p" SEMIO_NORM_DESCRIPTOR_OUTPUT="$N/🗑️generated/live-descriptors" sh check.sh "$log" test --lib --no-fail-fast -- --test-threads=1 )
  echo "== $p"; grep -aE "^test result|^error|No space|\.\.\. FAILED$|^exit" "$log" | cut -c1-200 | head -20
done
touch "$N/🗑️generated/lib-rounds-done"
