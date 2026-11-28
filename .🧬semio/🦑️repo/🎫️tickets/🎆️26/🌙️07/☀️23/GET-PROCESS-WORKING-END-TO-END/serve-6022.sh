#!/bin/zsh
# 🌐️ Restarts the Process 3D react prototype dev server on 6022 with the launcher's env (recipe: native-dev-serve-recipe.md) and a cleared vite cache.
R=/Users/ueli/Documents/semio; T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
B=$R/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
P=$(lsof -nP -t -iTCP:6022 -sTCP:LISTEN); [ -n "$P" ] && kill $P && sleep 3
export SEMIO_VITE_CACHE_DIRECTORY=$R/.cache/b/p/m/vite/state/process3d-react-prototype SEMIO_LANGUAGE=en SEMIO_PLUGIN=process3d SEMIO_RENDERER=react SEMIO_BUILD_MODE=prototype VITE_SEMIO_PLUGIN=process3d VITE_SEMIO_RENDERER=react S_OS_PORT=6022
rm -rf $SEMIO_VITE_CACHE_DIRECTORY
cd $R && nohup $B node_modules/vite/bin/vite.js --mode prototype --config "$R/✏️s/🧑‍💻dev/🎭️variants/🏭️process/🏗️builder/🌐️vite/🟦️.ts" --configLoader native --host 127.0.0.1 --port 6022 --strictPort > $T/🗑️generated/serve-6022.txt 2>&1 &
