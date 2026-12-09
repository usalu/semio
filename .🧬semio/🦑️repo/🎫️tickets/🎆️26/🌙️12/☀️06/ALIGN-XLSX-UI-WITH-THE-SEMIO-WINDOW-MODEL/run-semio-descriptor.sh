#!/bin/zsh
S=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-ViCDUs/9777e8c0-f623-41be-b6dc-e02bd36cab45/scratchpad
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL"
BUN=/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
cd /Users/ueli/Documents/semio
$S/peak.sh &
$BUN $T/grant-run.ts ${GRANT:-5600} $T/hub-descriptors.sh ${@:-semio} > $S/d-semio.log 2>&1
echo DONE $? >> $S/d-semio.log
