#!/bin/zsh
# Measures the real peak of one compile unit under a capacity grant (the warden governs a granted unit by its grant, not by the carving ceiling).
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL"
BUN=/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
cd /Users/ueli/Documents/semio
JOBS=1 $BUN $T/grant-run.ts 4096 /usr/bin/time -l $T/hub-cargo.sh "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🧿️semio/📦️packages/🦀️rust" build --lib -p semio-hub-stdio-semio > $T/🗑️generated/measure.log 2>&1
echo DONE $? >> $T/🗑️generated/measure.log
