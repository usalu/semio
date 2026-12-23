#!/bin/sh
# 🛑️ Stops the playground server on port 60345 (and the dev command above it); it holds about 0.8 GB while nothing tests. Usage: sh <this file>
port="${S_OS_PORT:-60345}"
for pid in $(lsof -tiTCP:"$port" -sTCP:LISTEN); do
  parent=$(ps -o ppid= -p "$pid" | tr -d ' ')
  case "$(ps -o command= -p "$parent")" in *"dev playground remodel"*) kill "$parent" ;; esac
  kill "$pid" 2>/dev/null
done
waited=0
while lsof -tiTCP:"$port" -sTCP:LISTEN >/dev/null; do [ "$waited" -lt 30 ] || { echo "port $port stays busy"; exit 4; }; sleep 1; waited=$((waited + 1)); done
