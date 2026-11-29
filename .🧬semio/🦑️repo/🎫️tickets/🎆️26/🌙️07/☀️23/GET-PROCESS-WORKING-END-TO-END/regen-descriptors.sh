#!/bin/zsh
# usage: regen-descriptors.sh [metal wood robotic concrete demonstrator process]   (default: all)
# Emit via SEMIO_DESCRIBE_EMIT_DIR, copy the pair, rerun descriptor_is_fresh without the env var. Run under: repo capacity run --memory=4096 --cpu=2 -- <this>
R=/Users/ueli/Documents/semio
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
export PATH="$R/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$HOME/.bun/bin:$PATH"
export CARGO_TARGET_DIR="$T/🗑️generated/native-tests/target"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
EMIT="$T/🗑️generated/descriptors/emit"; LOG="$T/🗑️generated/descriptors"
EXT="$R/✏️s/🔌️plugins/🏭️process/🧩️extensions"
[ $# -eq 0 ] && set -- metal wood robotic concrete demonstrator
rc=0
for c in "$@"; do
  case $c in
    metal)  W="$EXT/🔩️metal";  C="$W/🧩️component"; K=semio-s-plugin-process-metal-component; ID=process-extension-metal;;
    wood)   W="$EXT/🪵️wood";   C="$W/🧩️component"; K=semio-s-plugin-process-wood-component; ID=process-extension-wood;;
    robotic) W="$EXT/🤖️robotic"; C="$W/🧩️component"; K=semio-s-plugin-process-robotic-component; ID=process-extension-robotic;;
    concrete) W="$EXT/🧱️concrete"; C="$W/🧩️component"; K=semio-s-plugin-process-concrete-component; ID=process-extension-concrete;;
    process) W="$R/🌎️hub/🧩️compositions/🏭️process/🧩️component/📦️packages/🦀️rust"; C="$R/🌎️hub/🧩️compositions/🏭️process/🧩️component"; K=semio-hub-process-component; ID=;;
    demonstrator) W="$R/🌎️hub/🧩️compositions/🎪️demonstrator/🧩️component/📦️packages/🦀️rust"; C="$R/🌎️hub/🧩️compositions/🎪️demonstrator/🧩️component"; K=semio-hub-demonstrator-component; ID=;;
    *) echo "unknown $c"; rc=2; continue;;
  esac
  rm -rf "$EMIT/$c"; mkdir -p "$EMIT/$c"
  (cd "$W" && SEMIO_DESCRIBE_EMIT_DIR="$EMIT/$c" cargo test -j 2 -p $K descriptor_is_fresh) > "$LOG/emit-$c.txt" 2>&1; e1=$?
  echo "$c emit exit $e1"
  D=$(find "$EMIT/$c" -mindepth 1 -maxdepth 1 -type d | head -1)
  if [ -z "$D" ] || [ ! -s "$D/🔣️.json" ] || [ ! -s "$D/🛂️.descriptor.semio" ]; then echo "$c: no emitted pair"; rc=1; continue; fi
  cp "$C/🔣️.json" "$LOG/old-$c.json"
  cp "$D/🔣️.json" "$C/🔣️.json"; cp "$D/🛂️.descriptor.semio" "$C/🛂️.descriptor.semio"
  (cd "$W" && cargo test -j 2 -p $K descriptor_is_fresh) > "$LOG/verify-$c.txt" 2>&1; e2=$?
  echo "$c verify exit $e2"
  [ $e2 -ne 0 ] && rc=1
done
echo "overall exit $rc"; exit $rc
