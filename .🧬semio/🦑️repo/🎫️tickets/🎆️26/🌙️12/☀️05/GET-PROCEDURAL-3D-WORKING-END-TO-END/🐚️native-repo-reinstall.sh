#!/usr/bin/env bash
# 🔩️ Rebuilds and installs the native `repo` command through the freshly installed launcher seed (which reads the live contracts), retrying on live-tree churn (75/76); logs to $1.N.log, final code to $1.exit.
log="$1"; L="${XDG_DATA_HOME:-$HOME/.local/share}/semio/launcher/bin"
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_WORKSPACE_ROOT="$PWD"
for i in $(seq 1 6); do
  PATH="$L:$PATH" "$L/repo" run repo-mcp:install > "$log.$i.log" 2>&1; code=$?
  echo "attempt $i exit $code" >> "$log.attempts"
  [ "$code" -ne 75 ] && [ "$code" -ne 76 ] && break
  sleep 30
done
echo "$code" > "$log.exit"
