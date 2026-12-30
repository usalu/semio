# Usage: sh lib-round.sh  runs the lib tests of the six norm plugins in one build after another
N="$(cd "$(dirname "$0")" && pwd)"
for p in energy product-data eurocode eurocode-ground eurocode-structural eurocode-materials; do
  log="$N/🗑️generated/live-$p-lib.txt"
  ( cd "$N" && PLUGINS="$p" SEMIO_NORM_DESCRIPTOR_OUTPUT="$N/🗑️generated/live-descriptors" sh check.sh "$log" test --lib --no-fail-fast -- --test-threads=1 )
  echo "== $p"; grep -aE "^test result|^error|No space|\.\.\. FAILED$|^exit" "$log" | cut -c1-200 | head -20
done
