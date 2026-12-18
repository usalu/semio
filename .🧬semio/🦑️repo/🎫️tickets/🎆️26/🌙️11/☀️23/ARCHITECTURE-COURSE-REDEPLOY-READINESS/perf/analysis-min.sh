#!/bin/sh
# 🔬️ Rebuilds the unminified sourcemapped analysis site into the ticket's generated directory and serves it on 6065. Usage: sh analysis.sh (from the repository root)
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS"
G="$PWD/$T/🗑️generated/perf2"
SITE_DIRECT_PLACEHOLDER_PDFS=1 SITE_DIRECT_VITE_ARGS="--sourcemap --outDir $G/analysis-min --emptyOutDir" node "$T/site-direct.ts" build release > "$G/analysis-min-build.log" 2>&1 || { tail -20 "$G/analysis-build.log"; exit 1; }
PID=$(lsof -tiTCP:6065 -sTCP:LISTEN 2>/dev/null | head -1); [ -n "$PID" ] && kill "$PID"
nohup node "$T/site-serve.ts" "$G/analysis-min" 6065 > "$G/serve-analysis-min.log" 2>&1 &
sleep 1
