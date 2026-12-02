#!/bin/zsh
# 🏗️ Rebuilds the stdio-office wasm (guarded, retries foreign in-flight breaks), publishes and activates it on the S dev host; every heavy step runs under a capacity grant, or the host warden ends it as unadmitted.
T=${0:A:h}; R=/Users/ueli/Documents/semio; L=$T/🗑️generated/claude-pane; mkdir -p $L; BUILD_MEMORY=${BUILD_MEMORY:-6144}
BUN=$R/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
W=$L/native/target/wasm32-wasip2/wasm-prototype/semio_hub_stdio_office_component.wasm
for i in 1 2 3 4; do
  JOBS=3 MIN_DISK_GIB=${MIN_DISK_GIB:-20} ABORT_DISK_GIB=${ABORT_DISK_GIB:-12} repo capacity run --memory=$BUILD_MEMORY --lang=en -- $T/claude-resource-guard.sh $T/claude-office-only-wasm.sh > $L/office-build-$i.log 2>&1; c=$?
  print -r -- "build attempt $i exit=$c"; [ $c = 0 ] && break
  grep -E "^error" $L/office-build-$i.log | head -5; sleep 300
done
[ $c = 0 ] || exit $c
cd "$R/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript"
repo capacity run --memory=1536 --lang=en -- $BUN $T/claude-fulls-publish.ts stdio-office=$W > $L/publish.log 2>&1 || { print -r -- "publish exit=$?"; exit 1; }
repo capacity run --memory=1536 --lang=en -- $BUN $T/claude-fulls-activate.ts s space stdio stdio-office > $L/activate.log 2>&1 || { print -r -- "activate exit=$?"; exit 1; }
ls -lT $R/.cache/b/p/m/browser/prototype/modules/💼️stdio-office/semio_hub_stdio_office_component.core.wasm
