#!/bin/sh
# 🔨️ Rebuilds the release site graph-free and restarts the static server of the built directory on 6062. Usage: sh rebuild.sh (from the repository root)
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS"
G="$PWD/$T/🗑️generated/perf"
node "$T/site-direct.ts" build release > "$G/direct-build.log" 2>&1 || { tail -20 "$G/direct-build.log"; exit 1; }
PID=$(lsof -tiTCP:6062 -sTCP:LISTEN 2>/dev/null | head -1); [ -n "$PID" ] && kill "$PID"
nohup node "$T/site-serve.ts" "$PWD/🎓️teaching/🏛️architecture/📚️course/📦️packages/🟦️typescript/dist/release" 6062 > "$G/serve-6062.log" 2>&1 &
sleep 1
