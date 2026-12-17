#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END"
G="$T/🗑️generated/g2d-symmetry"
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d"
START=$(date +%s)

for c in ${=CRATES:-snapshot diff create-tile schema inferences v1 ""}; do
  name="semio-s-artifact-wfc-grid2d${c:+-$c}"
  while :; do
    if [ -n "$ADOPT" ]; then while kill -0 $ADOPT 2>/dev/null; do sleep 15; done; code=$(grep -qE "NOT RUN \(capacity|not enough free memory" "$G/rerun-$name.txt" && echo 2 || echo 1); ADOPT=; else
    /private/tmp/claude-501/wfc-build-lock.sh env SEMIO_CARGO_LANE_CAPACITY_BYTES=48000000000 repo cargo --parallelism=1 --store=shared --configuration=prototype --language=en -- test --locked -p $name > "$G/rerun-$name.txt" 2>&1
    code=$?; fi
    if { [ $code -eq 2 ] || [ $code -eq 75 ] || grep -qE "NOT RUN \(capacity|not enough free memory" "$G/rerun-$name.txt"; } && ! grep -q "test result" "$G/rerun-$name.txt"; then
      [ $(( $(date +%s) - START )) -gt 36000 ] && break
      sleep 600; continue
    fi
    break
  done
  echo "CRATE $name exit=$code" >> "$G/summary-rerun.txt"
  grep -E "test result|FAILED|panicked|^error" "$G/rerun-$name.txt" | cut -c1-300 >> "$G/summary-rerun.txt"
done
echo "DONE" >> "$G/summary-rerun.txt"
