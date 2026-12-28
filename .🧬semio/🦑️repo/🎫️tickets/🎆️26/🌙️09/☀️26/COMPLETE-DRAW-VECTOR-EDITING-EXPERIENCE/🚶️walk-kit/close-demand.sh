#!/bin/zsh
# usage: close-demand.sh <origin> — the close-demand evidence on a fresh build: 20 rounds, then 10 minutes of drawing; one browser at a time, closed by the walk.
kit="${0:A:h}" ticket="${0:A:h:h}"
cd /Users/ueli/Documents/semio
export SEMIO_LANGUAGE=en WALK_CHANNEL=chrome
status=0
for run in "rounds 0 900" "session 10 1500"; do
  read name minutes deadline <<< "$run"
  out="$ticket/🗑️generated/close-demand/$name"
  mkdir -p "$out"
  SEMIO_MINUTES=$minutes SEMIO_ROUNDS=20 perl -e 'alarm shift; exec @ARGV' $deadline node "$kit/acceptance.mjs" --serve "$1" --shard close-demand-$name --out "$out" --journey probe --probe "$kit/probes/close-demand.mjs" --locale en > "$out/run.log" 2>&1
  grep -E "\[close-demand\]|\[accept\]|actor-trapped|WorkLimit" "$out/run.log" | tail -5
  grep -q "\[accept\] en probe pass" "$out/run.log" || status=1
done
exit $status
