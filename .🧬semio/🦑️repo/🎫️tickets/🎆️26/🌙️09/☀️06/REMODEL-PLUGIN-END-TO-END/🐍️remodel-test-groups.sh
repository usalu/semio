#!/bin/sh
# 🧪️ Runs the open remodel Rust test groups one after another through the direct Cargo script. Usage (repo root): sh <this file>
export SEMIO_UNIT_CACHE_REMOTE=off
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
direct="$ticket/🐍️cargo-direct-test.sh"
editor="$ticket/🗑️generated/editor-target.sh"
sed 's/ --lib -- "\$filter"/ --test editor -- "$filter"/' "$direct" > "$editor"
grep -q -- "--test editor" "$editor" || { echo "editor script not derived"; exit 2; }
run() { echo "## $*"; sh "$@"; echo "## exit $?"; }
run "$direct" semio-s-artifact-remodel-remodeling-video ""
run "$direct" semio-s-artifact-remodel-remodeling advertised_formats
run "$editor" semio-s-artifact-remodel-remodeling notifies
run "$editor" semio-s-artifact-remodel-remodeling view_verbs_refuse_unknown_names
run "$direct" semio-s-artifact-remodel-remodeling-session ""
