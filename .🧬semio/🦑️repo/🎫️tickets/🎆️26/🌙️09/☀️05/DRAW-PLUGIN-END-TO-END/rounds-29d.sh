#!/bin/sh
# 🔁️ Up to five build-stage rounds from the live sources; records duration, units compiled/reused and stale files per round, never bypasses the stale check.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
G="$T/🗑️generated"
R="$G/rounds-s29d.txt"
for n in 1 2 3 4 5; do
  run="s29d$n"; start=$(date +%s)
  echo "round $n start $(date +%T)" >> "$R"
  sh "$T/final-e2e-29.sh" "$run" > "$G/final-$run.out" 2>&1
  dur=$(( $(date +%s) - start ))
  log=$(ls -t "$G"/draw-native-component-r*-${run}w*.log 2>/dev/null | head -1)
  units=$(grep -a "unit(s) compiled" "$log" 2>/dev/null | tail -1 | grep -o "[0-9]* unit(s) compiled, [0-9]* reused")
  echo "round $n duration ${dur}s units: $units status: $(tr '\n' ' ' < "$G/final-$run.status" 2>/dev/null)" >> "$R"
  if grep -aq "stage failed" "$G/final-$run.status" 2>/dev/null; then
    repo tools exec --light bun -- "$T/stale-list-29.ts" ".cache/b/p/m/browser/prototype/modules/🖍️draw" 2>&1 | grep '"path"' | sed 's/.*"path": "//;s/",*$//' | sed 's|🧰️framework/||' >> "$R"
    continue
  fi
  echo "round $n staged-or-later $(date +%T)" >> "$R"
  break
done
echo "rounds done $(date +%T)" >> "$R"
