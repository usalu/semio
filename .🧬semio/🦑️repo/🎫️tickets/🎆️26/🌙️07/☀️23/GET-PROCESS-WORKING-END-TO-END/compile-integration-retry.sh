#!/bin/bash
# usage: compile-integration-retry.sh NAME DIR  (waits for 8 GiB free on the rust image, up to 5 attempts)
N=$1; D=$2; R=/Users/ueli/Documents/semio; G="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/🗑️generated"
for a in 1 2 3 4 5; do
  until [ "$(df -k "$R/.cache/b/r/m" | awk 'NR==2{print int($4/1048576)}')" -ge 8 ]; do sleep 20; done
  cd "$D" && repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --workspace --tests > "$G/compile-integration-$N-a$a.log" 2>&1 < /dev/null
  rc=$?; echo "attempt $a rc $rc" >> "$G/compile-integration-$N.status"
  if [ $rc -eq 0 ] || ! grep -qE "No space left|NOT RUN" "$G/compile-integration-$N-a$a.log"; then break; fi
done
echo "done rc $rc" >> "$G/compile-integration-$N.status"
