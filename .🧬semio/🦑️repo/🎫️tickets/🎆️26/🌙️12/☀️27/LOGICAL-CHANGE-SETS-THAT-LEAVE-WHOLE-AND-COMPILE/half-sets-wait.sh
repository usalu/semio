#!/bin/sh
# usage: half-sets-wait.sh; waits until 100 source files passed the observer since its start (30 December, 11:08), then one hour more, then checks ten halves.
C="$(cd "$(dirname "$0")" && pwd)" || exit 9
until [ "$(python3 -I "$C/half-sets.py" --since "2026-12-30 11:08" 2>/dev/null | sed -nE 's/.*: ([0-9]+) source puts judged.*/\1/p')" -ge 100 ]; do sleep 300; done 2>/dev/null
date; sleep 3600; cat "$C/half-sets-run.json"; echo; python3 -I "$C/half-sets.py" --since "2026-12-30 11:08" | head -10; python3 -I "$C/half-sets-check.py" 10 | cut -c1-420
