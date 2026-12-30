#!/bin/sh
# Deciding checks of disk-stop-teaches-the-need-stage: its own tests in the overlay first (little memory), then types with TypeScript 7 for at most 15 minutes, so that the slot is never held in vain. Run through hub-slot.py from the checkout root.
export SEMIO_REPO_SELF_REINSTALL=off
S="$HOME/.local/share/semio/disk-stop-teaches-the-need-stage"
date; repo --language=en stage test "$S" -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/💽️stopped-growth/🧪️tests/🟦️.ts"; echo "TESTS exit $?"
date; timeout -s INT -k 30 900 repo --language=en stage typecheck "$S"; echo "TYPES exit $? (124: no room within 15 minutes, no verdict)"; date
