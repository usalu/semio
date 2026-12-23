# Reopens cuts of the wedged log (2 records = one edit, then all 8) each in a new gateway process.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/*26/*12/*22/COMPLETE*)"
B=$PWD/.cache/native-mcp/sets/1; G="$T/🗑️generated/runtime/soak"
export SOAK_MODELS=$B/note/location.local-test.json SOAK_CATALOG=$B/catalog
for n in 2 8; do
  echo "=== $n records"; python3 "$T/runtime-soak/cut-log.py" "$T/cancel-wedge/workspace-semio/events.semio" $n "$G/cut$n"
  node "$T/runtime-soak/reopen.mjs" "$G/cut$n" "$G/reopen$n" "$B/gateway"; echo "exit $?"
done
