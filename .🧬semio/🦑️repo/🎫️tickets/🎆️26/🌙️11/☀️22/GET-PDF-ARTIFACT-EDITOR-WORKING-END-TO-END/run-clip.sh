#!/bin/sh
# usage: run-clip.sh step  (host on 6282)
cd /Users/ueli/Documents/semio
export PDF_PANE_URL=http://127.0.0.1:6282/ PDF_JOURNEY_FIXTURES="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/🗑️generated/a-5qfv60/f" PDF_JOURNEY_OUT=clip-run
B=$(ls $PWD/.cache/b/t/m/bun/*/bun | head -1)
perl -e 'alarm 500; exec @ARGV' "$B" "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/sweep-content.ts" "$@"
