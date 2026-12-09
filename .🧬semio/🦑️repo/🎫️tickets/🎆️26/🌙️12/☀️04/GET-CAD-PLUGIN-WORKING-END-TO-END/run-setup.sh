#!/usr/bin/env bash
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END"; B='🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🐚️.sh'
SEMIO_REPO_SEAL=promote bash "$B" setup > "$T/🗑️generated/bootstrap-promote4.log" 2>&1
n=21
while [ $n -le 28 ]; do
  bash "$B" setup > "$T/🗑️generated/bootstrap-setup$n.log" 2>&1; c=$?
  echo EXIT=$c >> "$T/🗑️generated/bootstrap-setup$n.log"
  [ $c = 0 ] && break
  [ $c = 137 ] || grep -q "exceeds its source limit" "$T/🗑️generated/bootstrap-setup$n.log" && break
  n=$((n+1))
done
echo FINISHED >> "$T/🗑️generated/bootstrap-setup$n.log"
