#!/bin/sh
# usage: retry-transient.sh LOG repo-args... ; reruns up to 8 times while the log shows another agent's in-flight edit (load/syntax errors)
cd /Users/ueli/Documents/semio; export PATH="$HOME/.local/share/semio/launcher/bin:$PATH"
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/🗑️generated"
log="$G/$1"; shift
n=0
while [ $n -lt 8 ]; do
  n=$((n+1)); repo "$@" > "$log" 2>&1; code=$?
  if [ $code -ne 0 ] && grep -qE "Cannot find module|originally declared here|Export named .* not found|SyntaxError|Multiple exports|module load failed|outside the checkout|LanguageTextError|broker closed|the-broker-closed" "$log" && [ $n -lt 8 ]; then sleep 90; continue; fi
  echo "exit $code (attempt $n)" >> "$log"; break
done
