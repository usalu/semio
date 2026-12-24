#!/bin/sh
# Restart the plan B server on :6320 and wait until it listens.
T="$(cd "$(dirname "$0")/.." && pwd)"
pids=$(lsof -tnP -iTCP:6320 -sTCP:LISTEN) && kill $pids && sleep 2
nohup sh "$T/planb-serve.sh" > "$HOME/.frz/planb/serve.log" 2>&1 &
for i in $(seq 90); do lsof -tnP -iTCP:6320 -sTCP:LISTEN >/dev/null && exit 0; sleep 1; done
exit 1
