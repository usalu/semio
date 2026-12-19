#!/bin/bash
# usage: chaos2.sh <label> <env assignments...>  — the chaos spec against a throw-away production-mode proctor of its own (own data folder under 🗑️generated/chaos2/<label>), ports shifted by REHEARSAL_PORT_SHIFT (default 20: site 6083, proctor 8813, control 8814)
R='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS'
export BUN='/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun'
export PLAYWRIGHT_BROWSERS_PATH='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright'
label="$1"; shift
C="$R/🗑️generated/chaos2"; mkdir -p "$C/$label"
cd /Users/ueli/Documents/semio
export REHEARSAL_PROCTOR_BINARY="${PROCTOR_BIN:-$C/bin/proctor}" SITE_DIRECT_PDFS="$C/pdfs" SITE_DIRECT_PLACEHOLDER_PDFS=1 REHEARSAL_PORT_SHIFT="${REHEARSAL_PORT_SHIFT:-20}" REHEARSAL_REUSE_BUILD=1 REHEARSAL_PROCTOR_DATA="$C/$label/proctor-data" CHAOS_REPORT="$C/$label/report.json" CHAOS_CALM=1 CHAOS_LEAN=1 CHAOS_SAMPLE_S=60 CHAOS_TRAIL="$C/$label/trail"
for a in "$@"; do export "$a"; done
mkdir -p "$REHEARSAL_PROCTOR_DATA"
exec "$BUN" "$R/site-rehearsal.ts" "$C/${SITE_BUILD:-site-build}" --workers=1 --no-deps --project=chaos --output "$C/$label/pw"
