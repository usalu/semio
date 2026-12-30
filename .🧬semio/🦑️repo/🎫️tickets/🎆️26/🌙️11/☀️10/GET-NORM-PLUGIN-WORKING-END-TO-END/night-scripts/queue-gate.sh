# (24 Dec: cargo test holds the build folder until its last test ends, so a second run would only wait: the size limit switches l=2 off)
# one norm BUILD at a time; a run that has only run tests for 40 s lets the next one start (at most two runs). Holds the queue before the line named in norm-queue.txt.hold
cd /Users/ueli/Documents/semio; T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM*)"; Q="$T/norm-queue.txt"; quiet=0; ended=0
# a web core (cargo rustc, own target folder) runs beside one norm run; two web cores never run at once
# GAP: when a run has ended and checks of the sessions wait for memory, the next run waits until none is left, at most 180 s, bookings over 1,300 MB do not count
while :; do
  P=$(ps axo command= | LC_ALL=C cat)
  norm=$(printf '%s\n' "$P" | LC_ALL=C grep -E '^sh [^ ]*norm-frozen-build\.sh ' | awk '{print $3,$4}' | grep -v 'web-core' | sort -u | wc -l | tr -d ' ')
  web=$(printf '%s\n' "$P" | LC_ALL=C grep -cE '^sh [^ ]*web-core\.sh ')
  foreign=$(printf '%s\n' "$P" | LC_ALL=C grep -E '^[^ ]*bin/cargo (test|build) ' | LC_ALL=C grep -vc norm-frozen)
  if printf '%s\n' "$P" | LC_ALL=C grep -qE 'crate-name semio.*--out-dir [^ ]*p871e8' || ! printf '%s\n' "$P" | LC_ALL=C grep -qE '^[^ ]*/l/p871e8/debug/build/[^ ]*/out/semio_'; then quiet=0; else quiet=$((quiet+1)); fi
  free=$(memory_pressure 2>/dev/null | tail -1 | grep -oE '[0-9]+')
  next=$(grep -vxFf "$Q.started" "$Q" | grep -v '^#' | head -1)
  if [ -s "$Q.hold" ] && [ "$next" = "$(head -1 "$Q.hold")" ]; then l=0
  elif [ "$norm" -eq 1 ] && [ "$(df -m /System/Volumes/Data | tail -1 | awk "{print \$4}")" -ge 999999 ] && [ "$quiet" -ge 20 ] && [ "${free:-0}" -ge 55 ]; then l=2
  elif [ "$norm" -gt 0 ]; then l=0
  else o=$foreign; [ "$web" -gt 0 ] && [ "$o" -lt 1 ] && o=1; l=$((1+o)); case "$next" in 'shared web-core'*) [ "$web" -eq 0 ] || l=0;; esac; fi
  if [ "$norm" -gt 0 ]; then ended=0; elif [ "$l" -gt 0 ]; then
    now=$(date +%s); [ "$ended" -eq 0 ] && ended=$now
    if [ $((now-ended)) -lt 180 ]; then
      waiting=$(repo --language=en capacity status 2>/dev/null | awk '/^\[capacity\]   waiting /{for(i=1;i<=NF;i++) if($i=="MB," && $(i-1)<=1300) n++} END{print n+0}')
      [ "$waiting" -gt 0 ] && l=0
    fi
  fi
  [ "$(cat "$Q.limit")" = "$l" ] || { echo "$l" > "$Q.limit"; echo "$(date +%T) limit $l (norm $norm, quiet $quiet, foreign $foreign, free $free, next $next)"; }
  sleep 2
done
