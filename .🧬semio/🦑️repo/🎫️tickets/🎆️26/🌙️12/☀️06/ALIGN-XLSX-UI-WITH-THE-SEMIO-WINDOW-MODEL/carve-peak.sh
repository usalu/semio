#!/bin/zsh
# 🧮️ Samples the resident size of every rustc process of the stdio hub app and aggregate libs and keeps the peak per crate in the output file (megabytes). Stops when the file `stop` next to it exists.
out=$1; typeset -A peak
while [ ! -e "$out.stop" ]; do
  ps -axo rss=,command= | grep -E "rustc --crate-name semio_(hub_stdio|s_artifact_stdio_(semio|png|jpg|gif|bmp|tiff|svg))" | grep -v grep | while read rss rest; do
    c=$(echo "$rest" | sed -E 's/.*--crate-name ([a-z0-9_]+).*/\1/'); echo "$c $((rss/1024))"
  done | sort -k1,1 -k2,2nr | awk '!s[$1]++' > "$out.now"
  while read c m; do [ -z "${peak[$c]}" ] || [ $m -gt ${peak[$c]} ] && peak[$c]=$m; done < "$out.now"
  for c in ${(k)peak}; do echo "$c ${peak[$c]}"; done | sort -k2,2nr > "$out"
  sleep 1
done
