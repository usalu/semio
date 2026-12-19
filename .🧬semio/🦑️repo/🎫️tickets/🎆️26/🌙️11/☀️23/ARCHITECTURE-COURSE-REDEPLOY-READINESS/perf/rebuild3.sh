#!/bin/sh
# 🔨️ Rebuilds the release site with the stock site-direct.ts into generated/perf2/<name> (default rel3). Usage: sh rebuild3.sh [name] [--sourcemap] (from the repository root)
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS"
G="$PWD/$T/🗑️generated/perf2"
mkdir -p "$G"
SITE_DIRECT_VITE_ARGS="--outDir $G/${1:-rel3} --emptyOutDir ${2:-}" node "$T/site-direct.ts" build release > "$G/build-${1:-rel3}.log" 2>&1 || { grep -v "^\s*at " "$G/build-${1:-rel3}.log" | tail -8; exit 1; }
