#!/bin/sh
# 🧪️ Runs one generation3d app law by name fragment, retrying while a concurrent edit breaks the repo tooling; usage: app-laws-one.sh LOGNAME FRAGMENT
cd "$(dirname "$0")/../../../../../../.." || exit 1
T="$(pwd)/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END"
n=0
while [ $n -lt 10 ]; do
  n=$((n+1))
  SEMIO_LANGUAGE=en repo run "@semio-tech/s-composition-laws-rs:test-generation3d-app-laws" --skip-cache -- --law-filter "$2" > "$T/🗑️generated/$1.log" 2>&1
  code=$?
  grep -qE "Internal error: [0-9]+ errors building|BUILD_SOURCE_UNPARSEABLE|BUILD_SOURCE_CONFLICT|Another process kept editing|likely to he|No space left on device" "$T/🗑️generated/$1.log" || break
  sleep 90
done
echo "exit $code attempts $n" >> "$T/🗑️generated/$1.log"
