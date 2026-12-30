#!/bin/zsh
# Saves the likely own edits of one worker that has just come back, in two rounds: first the code folders and the tickets of December, then everything. Reads the worker only. Usage: m13-save.sh <m13>
T="${0:A:h}"; m=${1:-m13}; S="$HOME/.local/share/semio"; d=back-$(date +%Y-%m-%d-%H%M); cd /Users/ueli/Documents/semio || exit 2
echo "$(date +%T) $m first round $d"; python3 -I "$T/m13-quick.py" $m "$d-quick" && python3 -I "$T/fast-save.py" $m "$m-unpublished-$d-quick" 2 "$m$d-quick-likely-own.json"; echo "$(date +%T) $m first round exit $?"
zsh "$T/fresh-pass-2.sh" $m 1 "$d" m06-listing-two-2026-12-29; echo "$(date +%T) $m whole tree exit $?"; python3 -I "$T/unsealed-export.py" $m | head -3
