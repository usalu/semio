#!/usr/bin/env bash
# Waits until both editors boot (a peer's half-finished TS edit can break them), then runs fx-run-both.sh.
cd "$(dirname "$0")" || exit 2
O="../🗑️generated/fx-run"
for i in $(seq 1 40); do
  ok=1; for a in 2d 3d; do node run.mjs $a --only shell.editor-role --boot-timeout 90 --out ../🗑️generated/fx-smoke/boot-$a > /dev/null 2>&1 || ok=0; done
  echo "$(date +%H:%M) boot attempt $i ok=$ok" >> ../🗑️generated/fx-smoke/boot-wait.log
  [ $ok = 1 ] && break; sleep 120
done
[ $ok = 1 ] && bash fx-run-both.sh || echo "never booted" > "$O/done.flag"
