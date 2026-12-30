#!/bin/sh
# usage: fresh-rest.sh; after fresh-six.sh: m20 and m22 once more (stopped at 06:08 to let m06 and m17 go first), one at a time. Reads the machines only.
while pgrep -f fresh-six.sh >/dev/null; do sleep 15; done
cd "$HOME/.local/share/semio" || exit 1; export SEMIO_REPO_SELF_REINSTALL=off
for m in m20 m22; do nice python3 -B -I young-copy.py $m 130; done; echo done
