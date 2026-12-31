#!/bin/sh
# ⚖️ promote-old-and-new.sh: the same stages through would-promote.py and the candidate with the standing copy, one after the other, with the full capture; verdict, seconds and exit of each. For the decision whether the candidate goes into use.
T=$(cd "$(dirname "$0")" && pwd); O="$T/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/would-promote.py"; N="$T/would-promote.standing-candidate.py"; cd "$HOME/Documents/semio" || exit 9
one() { w=$1; p=$2; shift 2; b=$(date +%s); r=$(WOULD_PROMOTE_MINUTES=30 python3 -I "$p" "$@" 2>&1); c=$?; echo "== $w | exit $c | $(($(date +%s)-b)) s | $(date +%T)"; printf '%s\n' "$r" | grep -v '^\[gentle-copy\]' | tail -n 4 | sed "s#/private/tmp/[^ ]*/##g" | cut -c1-700; }
G2="gate-mended-landing-1-stage gate-mended-landing-2-stage gate-mended-landing-3-stage gate-mended-landing-4-stage"
one "NEW clean" "$N" $G2; one "NEW refused name" "$N" would-promote-refused-name-CHECK-ONLY-stage; one "NEW refused file" "$N" would-promote-refused-file-CHECK-ONLY-stage; one "NEW live, untouched" "$N" --live
one "OLD refused name" "$O" would-promote-refused-name-CHECK-ONLY-stage; one "OLD refused file" "$O" would-promote-refused-file-CHECK-ONLY-stage; one "OLD live, untouched" "$O" --live
