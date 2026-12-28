#!/bin/zsh
# 🔁️ Runs `test-built.sh` for one crate and repeats it only when sources changed while it was building, because a build of the live tree can read the two halves of one change at different times. Arguments as for `test-built.sh`.
ticket=${0:A:h}
cd "$ticket/../../../../../../.."
log="$ticket/🗑️generated/tests/$1.log"
for attempt in 1 2 3 4; do
  begun=$(date '+%Y-%m-%d %H:%M:%S')
  zsh "$ticket/test-built.sh" "$@"
  grep -qE '^test ' "$log" && break
  cp "$log" "${log%.log}.attempt-$attempt.log"
  changed=$(find 🧰️framework ✏️s/🔌️plugins/🗄️stdio 🌎️hub \( -name node_modules -o -name target \) -prune -o -type f \( -name '*.rs' -o -name Cargo.toml \) -newermt "$begun" -print 2>/dev/null | wc -l | tr -d ' ')
  print "$(date +%T) attempt $attempt failed, $changed sources changed meanwhile: $(grep -E '^error' "$log" | head -3 | cut -c1-200)"
  (( changed )) || break
done
grep -nE '^ +(left|right): |panicked at|^test |^error|^status|^built' "$log" | tail -n 30 | cut -c1-300
