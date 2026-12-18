#!/bin/sh
# 🔬️ Rebuilds the unminified sourcemapped analysis site into the ticket's generated directory and serves it on 6064. Usage: sh analysis.sh (from the repository root)
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS"
G="$PWD/$T/🗑️generated/perf"
SITE_DIRECT_PLACEHOLDER_PDFS=1 SITE_DIRECT_VITE_ARGS="--sourcemap --minify false --outDir $G/analysis-dist --emptyOutDir" node "$T/site-direct.ts" build release > "$G/analysis-build.log" 2>&1 || { tail -20 "$G/analysis-build.log"; exit 1; }
PID=$(lsof -tiTCP:6064 -sTCP:LISTEN 2>/dev/null | head -1); [ -n "$PID" ] && kill "$PID"
nohup node "$T/site-serve.ts" "$G/analysis-dist" 6064 > "$G/serve-analysis.log" 2>&1 &
sleep 1
