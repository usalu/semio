#!/bin/zsh
# usage: regen-descriptors.sh [metal wood robotic concrete demonstrator process]   (default: all)
# Emit via SEMIO_DESCRIBE_EMIT_DIR, copy the pair, then run descriptor_is_fresh again in the same binary. Every cargo runs through `repo cargo`.
R=/Users/ueli/Documents/semio
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
export PATH="$R/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$HOME/.bun/bin:$PATH"
export CARGO_TARGET_DIR="$T/🗑️generated/native-tests/target"
export CARGO_BUILD_BUILD_DIR="$T/🗑️generated/native-tests/build"
export CARGO_BUILD_RUSTC_WRAPPER="${CARGO_BUILD_RUSTC_WRAPPER-$T/native-acceptance-rustc.sh}" CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
LOG="$T/🗑️generated/${DESCRIPTOR_RUN:-descriptors}"; EMIT="$LOG/emit"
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
  (cd "$W" && CARGO_TERM_COLOR=never SEMIO_DESCRIBE_EMIT_DIR="$EMIT/$c" repo cargo --store=shared --configuration=prototype --parallelism=${GATE_JOBS:-3} -- test -p "$K" --lib descriptor_is_fresh) > "$LOG/emit-$c.txt" 2>&1; e1=$?
  echo "$c emit exit $e1"
  executable=$(sed -n 's/^ *Running unittests .* (\(.*\))$/\1/p' "$LOG/emit-$c.txt" | tail -1)
  if [ ! -x "$executable" ]; then echo "$c: no descriptor test executable"; rc=1; continue; fi
  D=$(find "$EMIT/$c" -mindepth 1 -maxdepth 1 -type d | head -1)
  if [ -z "$D" ] || [ ! -s "$D/🔣️.json" ] || [ ! -s "$D/🛂️.descriptor.semio" ]; then echo "$c: no emitted pair"; rc=1; continue; fi
  cp "$C/🔣️.json" "$LOG/old-$c.json"
  for file in 🔣️.json 🛂️.descriptor.semio; do
    cmp -s "$D/$file" "$C/$file" || cp "$D/$file" "$C/$file" || rc=1
  done
  (cd "$W" && unset SEMIO_DESCRIBE_EMIT_DIR && "$executable" descriptor_is_fresh) > "$LOG/verify-$c.txt" 2>&1; e2=$?
  echo "$c verify exit $e2"
  [ $e2 -ne 0 ] && rc=1
done
echo "overall exit $rc"; exit $rc
