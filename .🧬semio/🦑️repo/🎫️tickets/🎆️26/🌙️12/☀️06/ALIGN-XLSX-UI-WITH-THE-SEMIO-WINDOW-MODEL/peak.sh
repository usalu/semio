#!/bin/zsh
out=$1; max=0
while true; do
  r=$(ps -axo rss=,command= | grep "rustc --crate-name semio_hub_stdio_semio " | grep -v grep | awk '{print $1}' | sort -n | tail -1)
  [ -n "$r" ] && seen=1 && [ $r -gt $max ] && { max=$r; echo "$max" > $out; }
  [ -z "$r" ] && [ -n "$seen" ] && { echo "ended $max" >> $out; exit; }
  sleep 0.5
done
