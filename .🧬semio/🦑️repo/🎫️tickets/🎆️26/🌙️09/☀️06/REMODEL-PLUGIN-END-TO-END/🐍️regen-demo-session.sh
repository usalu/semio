#!/bin/sh
# 🎬️ Writes the demo-session example with the engine and copies it to the live tree; the next locked build brings it into ~/.rb/rm. Waits until more than
# 4 GB are free and builds under the shared lock. Usage (repo root): sh <this file>
export LC_ALL=en_US.UTF-8 SEMIO_UNIT_CACHE_REMOTE=off
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
asset="✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📚️examples/🎬️demo-session/🖼️assets/🗣️.dsl.semio"
export SEMIO_DEMO_SESSION_DOCUMENT="$PWD/$ticket/🗑️generated/demo-session.dsl.semio"
until [ "$(df -k /System/Volumes/Data | awk 'NR==2{print $4}')" -gt 4194304 ]; do sleep 60; done
sh "$ticket/🐍️cargo-direct-editor-test.sh" semio-s-artifact-remodel-remodeling regenerates_the_demo_session_example --ignored --nocapture || exit $?
cp "$SEMIO_DEMO_SESSION_DOCUMENT" "$asset"
ls -l "$asset"
