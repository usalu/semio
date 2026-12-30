#!/bin/sh
export SEMIO_LAND_REMOTE=never
# Red run: the repeat pause loop test on the loop text before the landing (that text, the test and its vectors staged); "2": the missing-file cases on repeat-pause-stage without their implementation.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
M="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/⏸️repeat-pause"
exec nice -n 15 repo stage test "$HOME/.local/share/semio/repeat-pause-red${1:-}-stage" --language en -- "$M/🧪️tests/🔄️loop.test.ts"
