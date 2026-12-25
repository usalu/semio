#!/bin/sh
# usage: component-watch.sh TASK_OUTPUT [first] — ends, saying why, when the build stops or links, or waits more than 3 minutes for image space or memory (the log keeps growing while it
# waits); with `first` also at the first 200 component units.
here=$(cd "$(dirname "$0")" && pwd); out=${1:?}
touch "$here/🗑️generated/watch-seen.txt"
while :; do
  log=$(ls -t "$here/🗑️generated"/components-*.log | head -1)
  grep -a '^\[local\] compile errors\|^\[local\] component ready' "$out" | tail -1 | grep . && break
  pgrep -f 'component-start.sh|component-local.sh' >/dev/null || { echo "[watch] the chain ended"; break; }
  # 📌️ A refused unit or a compile error is reported once, as it appears; the pass goes on.
  { sh "$here/compile-errors.sh" "$log" | sed 's/^/error /'; sed 's/\x1b\[[0-9;]*m//g' "$log" | grep -a 'waiting for grant growth was cancelled' | grep -ao 'semio_[a-z0-9_]*' | sort -u | sed 's/^/refused /';   [ "$(df -g . | awk 'NR==2{print $4}')" -lt 30 ] && echo "host below 30 GiB"
    echo "capacity evictions $(grep -c '"reason":"capacity"' "$HOME/.l/3f08/x/p-16c1dec9/m/u/y/evictions.jsonl")";   python3 -I "$here/large-crates.py" "$log" "$(grep -a -m1 '^\[start\] build' "$out" | awk '{print substr($3, 1, 5)}')"
      [ "$(df -m "$HOME/.l/3f08/x/p-16c1dec9/m" | awk 'NR==2{print $4}')" -lt 600 ] && echo "image below 600 MiB"
    } >"$here/🗑️generated/watch-now.txt"
  news=$(grep -vxF -f "$here/🗑️generated/watch-seen.txt" "$here/🗑️generated/watch-now.txt")
  [ -n "$news" ] && { printf '%s\n' "$news" >>"$here/🗑️generated/watch-seen.txt"; echo "[watch] new:"; printf '%s\n' "$news" | cut -c1-300 | head -30; break; }
  tail -n 60 "$log" | sed 's/\x1b\[[0-9;]*m//g' | awk '{ if (match($0, /(waiting|waited) [0-9]+ ?s/) && $0 ~ /image space|memory|broker|\[admission\]|\[capacity\]/) { s = substr($0, RSTART, RLENGTH); gsub(/[^0-9]/, "", s); if (s + 0 > 180) line = $0 } } END { if (line != "") { print "[watch] long wait: " substr(line, 1, 260); exit 0 } exit 1 }' && break
  if [ "${2:-}" = first ] && sed 's/\x1b\[[0-9;]*m//g' "$log" | grep -aqE '^\[native-build\] ([2-9][0-9]{2}|1[0-9]{3}) unit'; then break; fi
  sleep 30
done
date +%T; sed 's/\x1b\[[0-9;]*m//g' "$log" | grep -a '^\[native-build\] [0-9]* unit' | tail -1 | cut -c1-200; df -m "$HOME/.l/3f08/x/p-16c1dec9/m" | tail -1
