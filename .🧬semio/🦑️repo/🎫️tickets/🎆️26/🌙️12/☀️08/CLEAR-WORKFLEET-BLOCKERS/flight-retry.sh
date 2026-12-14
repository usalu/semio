#!/bin/zsh
# 🛫️ Flies repo-mcp:install and flies again only while the failure is the compiler admission wait (finished units are kept).
setopt NO_BG_NICE
cd /Users/ueli/Documents/semio || exit 2
out="$1"; export SEMIO_LANGUAGE=en
for round in 1 2 3 4 5 6; do
  log="$out-r$round.txt"
  echo "START round=$round $(date +%H:%M:%S)" >> "$out.status"
  repo run repo-mcp:install > "$log" 2>&1; rc=$?
  echo "END round=$round rc=$rc $(date +%H:%M:%S)" >> "$out.status"
  [ $rc -eq 0 ] && exit 0
  /usr/bin/grep -q 'admission-tempfail' "$log" || exit $rc
  /usr/bin/grep -qE '^error\[' "$log" && exit $rc
  sleep 10
done
exit 75
