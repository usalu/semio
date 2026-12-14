#!/bin/sh
# 🧩️ Builds the plugin component models the semio MCP gateway serves (note, gis, stdio-text, stdio, or the list given second), one after another with build-retry; logs under 🗑️generated/<prefix><suffix>.
s=${1:-a}
for p in ${2:-note gis stdio-text stdio}; do
  sh 🐚️build-retry.sh semio-hub-$p-component:component:prototype "$p-$s" $3; r=$?
  echo "$p exit $r ($(cat 🗑️generated/$p-$s-last.txt))"
  [ $r -eq 0 ] || grep -v "graph slice\|Waiting for\|still running\|still working\|is busy\|\[script\]\|\[phase\]" "🗑️generated/$(cat 🗑️generated/$p-$s-last.txt).txt" | grep -E "First failure|error\[|Failed:" | head -4 | cut -c1-300
done
