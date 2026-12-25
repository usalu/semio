#!/bin/sh
# usage: component-watch.sh LOG — one line per step of a component build: compiling, every 100 parts, stalls, errors, link, end.
f=${1:?log}; img=$HOME/.l/3f08/x/p-16c1dec9/m
until [ -f "$f" ]; do sleep 3; done
near=0; link=0; err=0; step=0; low=4300; room=0; ended=0; fails=0; last=0; still=0; quiet=0; size=0
while :; do
  l=$(grep -aoE '^\[native-build\] [0-9]+ unit\(s\) processed, [0-9]+ reused' "$f" | tail -1); set -- $(echo "$l" | grep -oE '[0-9]+'); d=$(( ${1:-0} + ${2:-0} ))
  [ "$d" -gt 0 ] && [ $step = 0 ] && { echo "COMPILING AGAIN $l $(date +%T)"; step=$((d/100*100+100)); }
  [ $step -gt 0 ] && [ "$d" -ge "$step" ] && { echo "PROGRESS $d parts $(date +%T)"; step=$((d/100*100+100)); }
  if [ "$d" -gt 0 ] && [ "$d" = "$last" ]; then still=$((still+1)); else still=0; last=$d; fi; [ $still = 18 ] && echo "NO NEW PART FOR 3 MIN at $d $(date +%T)"
  [ $near = 0 ] && [ "$d" -ge 1080 ] && { echo "NEAR LINK $d parts $(date +%T)"; near=1; }
  [ $link = 0 ] && grep -aq 'unit semio_hub_bim_component needs' "$f" && { echo "LINK STARTED $(date +%T)"; link=1; }
  r=$(grep -acE '^\[prototype-00-lean\] cargo exited' "$f"); [ "$r" -gt "$fails" ] && { echo "ROUND ENDED at $d parts $(date +%T)"; fails=$r; last=0; }
  m=$(df -m "$img" | awk 'NR==2{print $4}'); [ -n "$m" ] && [ "$m" -lt "$low" ] && { echo "IMAGE ROOM LOW $m MiB $(date +%T)"; low=$((m-700)); }
  w=$(tail -c 3000 "$f" | grep -aoE 'waiting [0-9]+ s for compiler image space: [0-9.]+ GiB free of the [0-9.]+ GiB' | tail -1); n=$(echo "$w" | grep -oE '[0-9]+' | head -1)
  if [ "${n:-0}" -ge 60 ]; then [ $room = 0 ] && echo "STANDS STILL FOR IMAGE ROOM: $w; remove ended lanes $(date +%T)"; room=1; else room=0; fi
  e=$(grep -acE '(^|\] )error(\[|:)' "$f"); [ "$e" -gt "$err" ] && { grep -aE '(^|\] )error(\[|:)' "$f" | tail -n $((e-err)) | head -6 | cut -c1-300; err=$e; }
  s=$(stat -f %z "$f"); if [ "$s" = "$size" ]; then quiet=$((quiet+1)); else quiet=0; size=$s; fi; [ $quiet = 30 ] && echo "NO OUTPUT FOR 5 MINUTES $(date +%T)"
  c=$(grep -acE '^\[snapshot-build\] attempt [0-9]+ ended' "$f"); [ "$c" -gt "$ended" ] && { grep -aE '^\[snapshot-build\] attempt [0-9]+ ended' "$f" | tail -1; ended=$c; }
  grep -aqE '^\[snapshot-build\] (attempt [0-9]+ ended 0|stopped)' "$f" && exit 0
  sleep 10
done
