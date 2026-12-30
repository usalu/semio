#!/bin/bash
# 🧾️ Pre-checks the interim set for procedural and the three extensions against the parked procedural lane, one component after another.
ticket="$(cd "$(dirname "$0")" && pwd)"; lane="$HOME/Library/Caches/semio/parked-lanes/p846f02"; base="$HOME/.l/3f08/c/143dba2ce8f1"
for component in semio-hub-procedural-component semio-s-plugin-flow-draw-component semio-s-plugin-flow-brep-component semio-s-plugin-flow-math-component; do
  echo "== $component"
  ROOT="$component" bash "$ticket/precheck-when-spare.sh" "$HOME/.l/3f08/interim-check" "$lane" "$base" "$HOME/.l/3f08/precheck-$component"
done
echo "ALL CHECKED"
