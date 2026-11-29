#!/bin/sh
# 🧪️ One serial Draw native cargo run: `native-green-run-2026-11-28.sh <label> <cargo args...>`; waits for 45 percent free memory, retries a warden cancel at most 3 times and a peer compile break outside Draw every 10 minutes (up to 2 hours). Every attempt writes its own log `🗑️generated/g28-<label>-a<N>.txt`, and its first error lines are appended to `🗑️generated/g28.attempts` with the attempt number before any retry.
cd "$(dirname "$0")/../../../../../../.."
G="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated"
mkdir -p "$G"
label="$1"; shift
free() { memory_pressure | awk '/free percentage/{gsub("%","",$NF);print $NF}'; }
cd "${WS:-✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing}" || exit 1
kills=0; waited=0; n=0; infra=0
while :; do
  for w in $(seq 60); do [ "$(free)" -ge 45 ] && break; sleep 30; done
  n=$((n+1)); L="$G/g28-$label-a$n.txt"
  SEMIO_LANGUAGE=en repo capacity run --memory=${MEM:-3500} --cpu=1 --jobs=1 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- "$@" > "$L" 2>&1
  code=$?
  echo "$label a$n exit $code $(date +%T)" >> "$G/g28.attempts"
  grep -aE "^error|could not compile|panicked|Internal error" "$L" | head -8 | cut -c1-300 | sed "s/^/$label a$n: /" >> "$G/g28.attempts"
  if grep -aqE "warden cancelled|Wächter|capacity hold|memory hold" "$L" && [ $kills -lt 3 ]; then kills=$((kills+1)); sleep 60; continue; fi
  if grep -aqE "could not compile .semio-(framework|plugin|ui|hub|os)" "$L" && ! grep -aqE "could not compile .semio-(s-artifact-draw|draw)" "$L" && [ $waited -lt 7200 ]; then waited=$((waited+600)); sleep 600; continue; fi
  if grep -aqE "Native Cargo owner preparation failed|Internal error" "$L" && ! grep -aqE "^error(\[|:) |could not compile" "$L" && [ $infra -lt 4 ]; then infra=$((infra+1)); sleep 120; continue; fi
  break
done
if [ "$code" = 0 ] && [ "$1" = test ]; then
  ran=$(grep -aE "^test result: ok\. [0-9]+ passed" "$L" | awk '{s+=$4} END{print s+0}')
  [ "$ran" -gt 0 ] || { code=97; echo "$label a$n: no test ran (zero 'test result' passed count)" >> "$G/g28.attempts"; }
fi
echo "DONE $label exit $code attempts $n" >> "$G/g28.attempts"
exit "$code"
