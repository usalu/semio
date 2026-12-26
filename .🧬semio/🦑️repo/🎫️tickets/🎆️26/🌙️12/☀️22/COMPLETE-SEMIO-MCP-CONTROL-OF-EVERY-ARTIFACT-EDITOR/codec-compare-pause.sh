#!/bin/sh
# ⏸️ Old against new gateway when a print runs into its budget: the gateway is stopped past the deadline, then the next call.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; N="$PWD/.cache/native-mcp"; G="$T/🗑️generated/measure/compare"; mkdir -p "$G"
models="$N/sets/2/note/location.local-test.json"; app='s.note.note@1/*#editor'
for side in old new; do
  gateway="$N/kept-models/gateway-set2-succession"; [ $side = old ] || gateway="$N/gateway-final-trace"
  echo "== note-$side-pause $(date +%T)"; COMPARE_PAUSE=170000 COMPARE_SHORT=1 timeout 900 node "$T/codec-compare.mjs" "$G/note-$side-pause" "$gateway" "$N/sets/2/catalog" "$models" "$app" 2>&1 | tail -12 | cut -c1-600
done
python3 - "$G" <<'PY'
import re, sys
def mask(path):
    text = open(path).read()
    text = re.sub(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", "<uuid>", text)
    return re.sub(r'"contentSha256": "[0-9a-f]{64}"', '"contentSha256": "<sha>"', text)
print("EQUAL" if mask(sys.argv[1] + "/note-old-pause/answers.json") == mask(sys.argv[1] + "/note-new-pause/answers.json") else "DIFFERENT", "note budget refusal")
PY
