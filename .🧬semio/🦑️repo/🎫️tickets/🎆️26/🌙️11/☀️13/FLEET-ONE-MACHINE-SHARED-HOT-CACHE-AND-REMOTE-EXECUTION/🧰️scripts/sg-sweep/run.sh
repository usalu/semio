#!/bin/zsh
# Stopgap until the sandbox image sweeper covers the short host base: every 120 s detach images of dead-owner sandboxes under /private/tmp/sg/* and remove the root.
for i in {1..720}; do
  for root in /private/tmp/sg/*(N/); do
    [[ -f $root/.owner ]] || { [[ $(( $(date +%s) - $(stat -f %m $root) )) -gt 900 ]] || continue; }
    pid=$(sed -n 's/.*"pid":\([0-9]*\).*/\1/p' $root/.owner 2>/dev/null)
    [[ -n $pid ]] && kill -0 $pid 2>/dev/null && continue
    hdiutil info | awk -v r="$root/" '/^image-path/{p=$3} /^\/dev\/disk[0-9]+\t/{if(index(p,r)==1)print length(p), $1}' | sort -rn | while read l dev; do hdiutil detach $dev -force >/dev/null 2>&1 && echo "$(date +%T) detached $dev ($root)"; done
    hdiutil info | grep -q "image-path *: $root/" || { rm -rf $root && echo "$(date +%T) removed $root"; }
  done
  sleep 120
done
