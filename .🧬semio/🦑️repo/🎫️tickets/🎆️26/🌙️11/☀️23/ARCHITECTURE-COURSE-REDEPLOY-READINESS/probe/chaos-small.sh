#!/bin/bash
# usage: chaos-small.sh <label> <env assignments...>   (small-scale deterministic chaos repro)
. /private/tmp/claude-501/s/742790127951/scratchpad/env.sh
label="$1"; shift
C="$R/🗑️generated/chaos"; mkdir -p "$C/$label"
cd /Users/ueli/Documents/semio
export SITE_DIRECT_PDFS="$C/pdfs" REHEARSAL_PORT_SHIFT=20 REHEARSAL_REUSE_BUILD=1 CHAOS_REPORT="$C/$label/report.json" CHAOS_CALM=1 CHAOS_SAMPLE_S=60
for a in "$@"; do export "$a"; done
exec "$BUN" "$R/site-rehearsal.ts" "$C/r1" --workers=1 --no-deps --project=chaos --output "$C/$label/pw"
