#!/bin/zsh
cd /Users/ueli/Documents/semio
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/cj"
deadline=$(($(date +%s)+5400))
: > "$G/loop2.log"
for crate in semio-framework-capacity-run-admission semio-framework-repo-cargo-growth semio-framework-capacity-run-request semio-framework-capacity-decision; do
 while :; do
  log="$G/cargo-$crate.log"
  SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --no-fail-fast -p $crate > "$log" 2>&1
  code=$?
  if [ $code -ne 0 ] && ! grep -q "^test result\|^error\[\|^error: could not compile\|panicked at" "$log"; then
   echo "$(date +%T) $crate not run (exit $code), retry" >> "$G/loop2.log"
   [ $(date +%s) -ge $deadline ] && { echo "$crate GIVEUP" >> "$G/loop2.log"; break; }
   sleep 180; continue
  fi
  echo "$(date +%T) $crate exit $code" >> "$G/loop2.log"; break
 done
done
echo ALLDONE >> "$G/loop2.log"
