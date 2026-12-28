#!/usr/bin/env bash
# first-ready and fit on the program code of the live tree: ready-tests-repair-stage changes neither test nor any program file.
export SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1; cd /Users/ueli/Documents/semio || exit 100
R='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready'
exec repo stage test "$HOME/.local/share/semio/ready-tests-repair-stage" --language en -- "$R/🧪️tests/🌅️first-ready/🟦️.ts" "$R/🧲️fit/🧪️tests/🟦️.ts"
