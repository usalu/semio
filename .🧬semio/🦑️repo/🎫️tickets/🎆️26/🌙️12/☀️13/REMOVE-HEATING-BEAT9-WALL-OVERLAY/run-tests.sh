#!/usr/bin/env bash
set -euo pipefail
cd /Users/niloufarghandehariyoon/Developer/semio
export SEMIO_TEACHING_LANGUAGE=en
uv run --project "/Users/niloufarghandehariyoon/Developer/semio/🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📦️packages/🐍️python" --python 3.12 --group test python -m unittest "🎓️teaching.🏛️architecture.⚡️energy.🔥️heating.🎬️clip.🧲️fundamentals.🎪️tests.🐍️" 2>&1 | tee "/Users/niloufarghandehariyoon/Developer/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/REMOVE-HEATING-BEAT9-WALL-OVERLAY/🗑️generated/unittest.log"
