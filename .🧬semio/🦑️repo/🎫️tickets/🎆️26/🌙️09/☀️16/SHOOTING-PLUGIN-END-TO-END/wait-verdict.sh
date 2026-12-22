#!/bin/sh
# ⏳️ Waits until the WGPU build or the native suites reach a verdict, ignoring attempts that repo repeats itself.
G="$(cd "$(dirname "$0")" && pwd)/🗑️generated"
current() { awk '/running the build again in/{n=0; delete l; next} {l[n++]=$0} END{for(i=0;i<n;i++) print l[i]}' "$1" 2>/dev/null | grep -av "admission-tempfail"; }
verdict() { current "$1" | grep -aqE "^error(\[E|: could not compile)|^test result|Tool execution failed|playground ready|Local: +http|ready at http|exited with code"; }
i=0
while [ "$i" -lt "${1:-50}" ]; do
  for n in projection-wgpu native-suites; do verdict "$G/$n.log" && { hit=1; }; done
  [ -n "$hit" ] && break
  i=$((i + 1)); sleep 10
done
date
for n in projection-wgpu native-suites; do
  echo "== $n $(current "$G/$n.log" | grep -ac 'Compiling ')"
  current "$G/$n.log" | grep -aE -A9 "^error(\[E|: )|^test result|Tool execution failed|ready at http|Local: +http" | cut -c1-330 | head -70
done
