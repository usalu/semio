#!/bin/zsh
# 🌐️ Supervised Process 3D react prototype dev server on 6022 (env from native-dev-serve-recipe.md): restarts vite whenever it exits; stop with `touch 🗑️generated/serve-6022.STOP`.
R=/Users/ueli/Documents/semio; T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; G=$T/🗑️generated
B=$R/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
export SEMIO_VITE_CACHE_DIRECTORY=$R/.cache/b/p/m/vite/state/process3d-react-prototype SEMIO_LANGUAGE=en SEMIO_PLUGIN=process3d SEMIO_RENDERER=react SEMIO_BUILD_MODE=prototype VITE_SEMIO_PLUGIN=process3d VITE_SEMIO_RENDERER=react S_OS_PORT=6022
rm -f $G/serve-6022.STOP
for p in $(lsof -nP -t -iTCP:6022 -sTCP:LISTEN 2>/dev/null); do kill $p; done; sleep 2
rm -rf $SEMIO_VITE_CACHE_DIRECTORY
cd $R
while [ ! -f $G/serve-6022.STOP ]; do
  repo capacity run --memory=1200 --cpu=1 -- $B node_modules/vite/bin/vite.js --mode prototype --config "$R/✏️s/🧑‍💻dev/🎭️variants/🏭️process/🏗️builder/🌐️vite/🟦️.ts" --configLoader native --host 127.0.0.1 --port 6022 --strictPort >> $G/serve-6022.txt 2>&1
  echo "vite exited $? $(date +%T)" >> $G/serve-6022-exits.txt; sleep 3
done
