#!/bin/zsh
# 🔁️ After compile-integration-2026-12-14.md reports green, rebuilds and republishes the hub and the four extensions from the new sources, then writes the d14-republished marker the scenario runner waits for; arguments resume with only the named components.
T=${0:A:h}; G=$T/🗑️generated
until [[ -f $T/compile-integration-2026-12-14.md ]] && grep -qx 'STATUS: GREEN' $T/compile-integration-2026-12-14.md; do sleep 60; done
(( $# )) || { rm -f $G/d14-republished; set -- process process-extension-robotic process-extension-metal process-extension-wood process-extension-concrete; }
for c in "$@"; do
  "$T/hub-republish-d14.sh" $c >> $G/d14-republish-all.log 2>&1 || { echo "$c failed" >> $G/d14-republish-all.log; exit 1; }
done
date +%T > $G/d14-republished
