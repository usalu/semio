#!/bin/sh
# 🚚️ Checks .cache/native-mcp/perf-src on a fleet worker, retrying while none has room, and prints the errors.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; O="$T/🗑️generated/measure/check-fleet"; mkdir -p "$O"
for attempt in $(seq 1 20); do
  repo fleet run --on=any cargo carried --source=.cache/native-mcp/perf-src --action=check --configuration=prototype --packages="${1:-semio-os-mcp,semio-plugin-actor-input}" --memory=2048 --output="$O" --language=en . > "$O/run.log" 2>&1; code=$?
  grep -q "Fleet observation exceeded\|no eligible worker" "$O/run.log" || break; sleep 60
done
echo "exit $code attempt $attempt"; python3 - "$O/run.log" <<'PY'
import re, sys
seen = set()
for block in re.split(r"\n(?=\S)", open(sys.argv[1], errors="replace").read()):
    if block.startswith("error"):
        where = re.search(r"--> .*?\.\./\.\./(\S+)", block)
        key = (block.splitlines()[0], where and where.group(1))
        if key not in seen and len(seen) < 30:
            seen.add(key); print(key[0][:200], "@", (key[1] or "")[-90:])
PY
