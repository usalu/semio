#!/usr/bin/env bash
# Usage: rerun-failed.sh   re-runs the modules that failed in suite-1 after the fixes (integration needs profile preview), writes 🗑️generated/suite-2.txt
T="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; RES="$T/🗑️generated/suite-2.txt"; : > "$RES"
P="🎓️teaching.🏛️architecture.⚡️energy"
for spec in "final $P.🏗️authoring.📚️references.🧪️tests.🐍️" "final $P.🧲️physics.🎬️clip.🧲️fundamentals.🧪️tests.🐍️" "preview $P.🏗️authoring.🎨️visuals.🧪️tests.🐍️integration" "final $P.🏗️authoring.🔤️fonts.🧪️tests.🐍️"; do
  profile="${spec%% *}"; module="${spec#* }"; start=$(date +%s)
  SEMIO_TEACHING_PROFILE="$profile" RUN_NAME=rerun TAIL=0 bash "$T/run-mac.sh" "$module" > /dev/null 2>&1; code=$?
  echo "$code $(( $(date +%s) - start ))s $profile $module" >> "$RES"
  cp "$T/🗑️generated/tests-rerun/last.log" "$T/🗑️generated/tests-rerun/$(echo "$module" | md5 -q).log"
done
