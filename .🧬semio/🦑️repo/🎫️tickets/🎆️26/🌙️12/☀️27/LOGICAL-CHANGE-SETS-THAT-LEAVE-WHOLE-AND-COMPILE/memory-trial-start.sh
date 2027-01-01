#!/bin/zsh
# 🧠️ The memory trial of both sync programs; the barrier for other heavy work stands only while it measures. Call: repo capacity run --memory=6144 -- zsh memory-trial-start.sh <new program> <old program>
T="${0:A:h}"; H="$HOME/.local/share/semio"; L="$H/light-turns/another-heavy-turn"
[[ -e "$L" ]] && ! grep -q "^change-sets: memory trial" "$L" && { print "REFUSED: another heavy turn:"; cat "$L"; exit 4; }
[[ -e "$H/trial-memory-15" ]] && { print "REFUSED: trial folder is still there"; exit 4; }
print "change-sets: memory trial of the sync program, since $(date +%T)" > "$L"
trap 'unlink "$L"' EXIT
trap 'exit 130' INT TERM HUP
print "begin $(date +%T)"
TRIAL=memory-pair-trial.py zsh "$T/base-trial.sh" "$1" "$H/trial-memory-15" --expect=today --old="$2"
code=$?
print "end $(date +%T), exit $code"
exit $code
