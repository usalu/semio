#!/usr/bin/env bash
# Waits for both editors to boot, then reruns the rows that fell back to the harness clock plus the addBar sequence.
cd "$(dirname "$0")" || exit 2
G="../🗑️generated/fx-smoke"
for i in $(seq 1 30); do ok=1; for a in 2d 3d; do node run.mjs $a --only shell.editor-role --boot-timeout 90 --out $G/vb-$a > /dev/null 2>&1 || ok=0; done; [ $ok = 1 ] && break; sleep 120; done
[ $ok = 1 ] || { echo never > $G/vf.done; exit 1; }
node run.mjs 2d --only tree,actions,act.,del.inspection-loadNodal,win.reset-panels,role.viewer-editor --out $G/vf-2d > $G/vf-2d.log 2>&1
node run.mjs 3d --only tree.loadcase-children,tree.groups-expand,act.setGranularity,del.inspection-loadNodal,win.reset-panels,role.viewer-editor --out $G/vf-3d > $G/vf-3d.log 2>&1
echo done > $G/vf.done
