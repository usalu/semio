#!/bin/sh
# 🎨️ The mesh pipeline and synthetic-orbit texture laws: builds both under one build lock and restores the remodel, mp4 and jpg sources of ~/.rb/rm when they do not compile, then runs without the lock. Usage (repo root): sh <this file>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
mesh="$PWD/$T/🗑️generated/texture-mesh"
editor="$PWD/$T/🗑️generated/texture-editor"
if [ -z "$SEMIO_TICKET_BUILD_LOCKED" ]; then
  rm -rf "$mesh" "$editor"; mkdir -p "$mesh" "$editor"
  SEMIO_TICKET_BUILD_LOCKED=1 /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" || exit $?
  export SEMIO_UNIT_CACHE_REMOTE=off
  python3 -I "$T/🐍️run-test-binaries.py" run "$mesh" untextured_pipeline filled_holes
  status=$?
  python3 -I "$T/🐍️run-test-binaries.py" run "$editor" reconstructs_the_synthetic_orbit_against_ground_truth --nocapture || status=$?
  exit $status
fi
export SEMIO_UNIT_CACHE_REMOTE=off
backup="$PWD/$T/🗑️generated/texture-before"
rm -rf "$backup"
owned="✏️s/🔌️plugins/📸️remodel
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg"
echo "$owned" | while read -r folder; do mkdir -p "$backup/$folder"; /usr/bin/rsync -a "$HOME/.rb/rm/$folder/" "$backup/$folder/"; done
restore() { echo "$owned" | while read -r folder; do /usr/bin/rsync -a --checksum --delete "$backup/$folder/" "$HOME/.rb/rm/$folder/"; done; echo "rm restored"; }
SEMIO_TICKET_RUN_STAGE="$mesh" sh "$T/🐍️cargo-multi-test.sh" semio-s-artifact-remodel-remodeling-mesh || { restore; exit 4; }
SEMIO_TICKET_RUN_STAGE="$editor" sh "$T/🐍️cargo-editor-test.sh" reconstructs_the_synthetic_orbit || { restore; exit 4; }
rm -rf "$backup"
