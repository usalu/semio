#!/bin/sh
# 🚃️ The runs owed by the stages, one stage at a time; a stage the light keeper already holds is left to it.
O=$(cd "$(dirname "$0")" && pwd)
one() { if ls "$HOME/.local/share/semio/light-turns/jobs/$2"-[0-9a-f]*.json >/dev/null 2>&1 && [ "$4" != anyway ]; then echo "$1: the light keeper holds $2, not started"; return; fi; echo "$(date +%T) start $1"; sh "$O/run.sh" "$1" "$2" "$O/$3"; echo "$(date +%T) end $1 exit $?"; }
one lanes1-own snapshot-lanes-are-copied-in-portions-stage lanes1-own.txt
one lanes1-red snapshot-lanes-are-copied-in-portions-red-CHECK-ONLY-stage lanes1-own.txt
one foreign-touched a-foreign-owner-stop-first-stage foreign-touched.txt anyway
one lanes1-all snapshot-lanes-are-copied-in-portions-stage lanes1.txt
one lanes2-red an-idle-lane-is-taken-over-red-CHECK-ONLY-stage lanes2-own.txt
one lanes2-older an-idle-lane-is-taken-over-on-portions-CHECK-ONLY-stage lanes2-older.txt
