# The runtime agent's acceptance steps on one set, one after the other without supervision: sh acceptance.sh <set folder> [short|full] [steps: soak reload kill series].
# short (before the plugin wave, at most 45 minutes): 60 edits, reload, one kill per phase, six cancel delays once. full (during the wave): 200 edits, reload, the whole kill run and series.
# Each step has its own wall limit, keeps its output in <ticket>/runtime-soak/accept-<set>-<form>/, prints one line `PASS|FAIL|TOO-SLOW|NOT-RUN|KILLED-BY-GUARD step number time` and does not stop the next one.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/*26/*12/*22/COMPLETE*)"
S="$T/runtime-soak"; B="$(cd "$1" && pwd)" || exit 1; shift
form=full; case "$1" in short|full) form="$1"; shift ;; esac
steps="${*:-soak reload kill series}"
tag="accept-$(basename "$B")-$form"
R="$S/$tag"; W="$T/🗑️generated/runtime/$tag"; mkdir -p "$R" "$W"
export SOAK_MODELS="$B/note/location.local-test.json" SOAK_CATALOG="$B/catalog" SEMIO_ESCROW_TRACE=1
if [ "$form" = short ]; then edits=60; soak=1080; reload=420; kill=480; series=600; delays=0,10,50,200,2000,5000; rounds=1
else edits=200; soak=16200; reload=5400; kill=9000; series=23400; delays=0,5,10,20,30,50,80,120,200,500,2000,5000; rounds=5; fi
G="$B/gateway"
if [ "$form" = full ]; then
  export SEMIO_MEMORY_GATE=1
  G="$W/gateway"; printf '#!/bin/sh\nexec repo capacity run --memory=1024 -- "%s" "$@"\n' "$B/gateway" > "$G"; chmod +x "$G"
fi
failed=0
clean() { ps -axww -o pid=,command= | grep -F "runtime/$tag/" | grep -v grep | awk '{print $1}' | while read -r pid; do kill "$pid" 2>/dev/null; done; }
step() {
  name="$1"; seconds="$2"; shift 2
  if ! node "$S/memory.mjs" > "$R/$name.memory.txt" 2>&1; then echo "NOT-RUN $name memory stayed short for 30 minutes 1800s"; failed=1; return; fi
  started=$(date +%s)
  : > "$R/$name.pids"; : > "$R/$name.guard"
  ( while :; do
      ps -axww -o pid=,rss=,command= | grep -F "runtime/$tag/" | grep ' stdio ' | grep -v grep >> "$R/$name.pids"
      repo capacity status 2>/dev/null | grep 'Memory guard: last action' >> "$R/$name.guard"
      sleep 15
    done ) & watch=$!
  perl -e 'alarm shift; exec @ARGV' "$seconds" "$@" > "$R/$name.txt" 2>&1; code=$?
  kill $watch 2>/dev/null; wait $watch 2>/dev/null
  guarded=""
  for pid in $(awk '{print $1}' "$R/$name.pids" | sort -u); do grep -q "cancelled.* pid $pid[^0-9]" "$R/$name.guard" && guarded="$pid"; done
  number="$(sed -n 's/^VERDICT //p' "$R/$name.txt" | tail -1)"
  if [ $code -ne 0 ] && [ -n "$guarded" ]; then verdict=KILLED-BY-GUARD; failed=1; number="the memory guard cancelled process $guarded ($R/$name.guard); ${number:-no result}"
  elif [ $code -eq 0 ]; then verdict=PASS
  elif [ $code -eq 142 ]; then verdict=TOO-SLOW; number="no result within its limit of $seconds s"; failed=1
  elif [ $code -eq 3 ]; then verdict=NOT-RUN; failed=1
  else verdict=FAIL; failed=1; [ -n "$number" ] || number="ended without a result (exit $code)"; fi
  echo "$verdict $name $number $(( $(date +%s) - started ))s"
  clean
}
for name in $steps; do
  case "$name" in
    soak) step soak $soak node "$S/soak.mjs" "$W/soak" "$G" $edits 3 ;;
    reload) step reload $reload node "$S/load-budget.mjs" "$W/soak/space" "$W/reload" "$SOAK_MODELS" "$SOAK_CATALOG" "$G" "$W/soak/acknowledged.json"
            step budget 60 node "$S/budget-report.mjs" "$W/reload/server.log" "$W/soak/space/.semio/events.semio"
            step budget-soak 60 node "$S/budget-report.mjs" "$W/soak/server.log" "$W/soak/space/.semio/events.semio" ;;
    kill) step kill $kill node "$S/kill.mjs" "$W/kill" "$G" $form ;;
    series) step series $series node "$S/series.mjs" "$W/series" "$SOAK_MODELS" "$SOAK_CATALOG" "$G" prepare,invoke,undo,checkout $delays $rounds ;;
  esac
done
exit $failed
