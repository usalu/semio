#!/bin/sh
# 🚂️ site-engines.sh [step…]: runs the engine steps of site-build.sh one after another through site-engine.sh and ends at the first refusal, so nothing waits for a message in between. The disk images of the first engine are the ones the later engines reuse.
# @see ./site-engine.sh
here=$(cd "$(dirname "$0")" && pwd)
[ $# -gt 0 ] || set -- surface editor graph fonts
for step in "$@"; do
  sh "$here/site-engine.sh" "$step" || { echo "[site-engines] stopped at $step"; exit 1; }
done
echo "[site-engines] all done"
