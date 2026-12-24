#!/bin/sh
# usage: when-free.sh <log> <cargo args...>   waits for the go file ~/.frz/underlay.go and until no other build runs for 40 s, then runs cargo in my frozen copy
log=$1; shift
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END"
go="$HOME/.frz/underlay.go"
q=0
while [ $q -lt 4 ]; do
  if [ ! -f "$go" ] || pgrep -fl 'components describe|dev playground|repo cargo|workspace:components|bin/cargo ' | grep -v when-free | grep -q .; then q=0; else q=$((q+1)); fi
  sleep 10
done
date "+start %T" > "$log"
FROZEN="$HOME/.frz/underlay2" SEMIO_LANGUAGE=en sh "$T/frozen-build.sh" cargo "$@" >> "$log" 2>&1
code=$?
date "+end %T exit $code" >> "$log"
grep -cE '^error' "$log"; grep -E '^(error|warning: unused)' "$log" | sort | uniq -c | sort -rn | head -40; tail -3 "$log"
