#!/usr/bin/env bash
set -euo pipefail
cd /Users/niloufarghandehariyoon/Developer/semio
export SEMIO_TEACHING_LANGUAGE=en
export SEMIO_TEACHING_PROFILE=preview
LOG="/Users/niloufarghandehariyoon/Developer/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/FREEZE-COOLING-OUTDOOR-PERSON/🗑️generated"
mkdir -p "$LOG"
uv run --project "/Users/niloufarghandehariyoon/Developer/semio/🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📦️packages/🐍️python" --python 3.12 --group test python -m unittest "🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.⚖️heating-comparison.🧪️tests.🐍️.OutdoorPasserStillTest" "🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.👥️internal-gains.🧪️tests.🐍️.OutdoorPasserStillTest" 2>&1 | tee "$LOG/unittest.log"
