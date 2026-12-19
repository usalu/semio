#!/bin/sh
# usage: one.sh <mode> <vp> <scheme>
cd "$(dirname "$0")"
for try in 1 2 3 4 5 6; do
  until [ "$(curl -s -o /dev/null -w %{http_code} http://127.0.0.1:6061/)" = 200 ]; do sleep 10; done
  until [ "$(vm_stat | awk '/Pages free/{printf "%d", $3*16384/1048576}')" -gt 900 ]; do sleep 20; done
  IDIOM_BASE="http://127.0.0.1:6061/$1" node sweep.mjs $2 $3 > one.txt 2>&1
  if grep -q "^## privacy-dialog-prefs" one.txt; then echo "== $1 $2 $3 try $try"; grep -E "^## .*(inset [1-9]|contrast [1-9]|gap [1-9]|frame [1-9]|track [1-9]|target [1-9]|scroll [1-9]|radius [1-9]|shadow [1-9]|float [1-9]|double [1-9]|bb [1-9])|^  [a-z0-9]|^  BB" one.txt | cut -c1-200; exit 0; fi
  sleep 10
done
echo "== $1 $2 $3 FAILED to run"
