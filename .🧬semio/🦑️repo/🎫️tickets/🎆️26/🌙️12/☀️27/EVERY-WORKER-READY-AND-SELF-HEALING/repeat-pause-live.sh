#!/bin/sh
# The named readiness tests on live text (the red stage only adds the new loop test and its vectors, so every other file is live).
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
python3 -I "$(dirname "$0")/banned-check.py" "$@" || exit 75
nice -n 15 repo stage test "$HOME/.local/share/semio/repeat-pause-red-stage" --language en -- "$@"; a=$?
echo "repeat pause live exit $a"; exit $a
