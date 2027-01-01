#!/bin/zsh
# 🧪️ The two behaviour trials before the first Mac, one after the other; each begins only while the small Macs wait less than 300 ms for the store.
T="${0:A:h}"; H="$HOME/.local/share/semio"; NEW="$H/second-build-program-15/repo"; N=/Users/Shared/semio-store/v1/native/darwin-aarch64/001797831175781-fb1d489bee6b1ff4/repo; C=/Users/Shared/semio-store/v1/bootstrap/code
M16="$C/48ceffa6a7d8d4a9a73b9ad5f02e1f8f060c924425359e23f99bf825b042f92f/files/bin/repo-darwin-aarch64"; HUB="$C/8c3af72fb2f5f6ef410463117b620f0206767c38b6978132433497c21094fdf6/files/bin/repo-darwin-aarch64"
calm() { local line ms; for n in {1..60}; do line=$(python3 -I "$T/../FAST-LANDINGS-AND-TESTS/hub-calm.py" store 2>&1 | tail -1); ms=${${line#*median }%% ms*}; print -r -- "${line[1,90]}"; [[ "$ms" == <-> && "$ms" -lt 300 ]] && return 0; sleep 60; done; print "NOT RUN: the store stayed slow for an hour"; return 1 }
one() { local name="$1"; shift; calm || return 1; print "=== $name begins $(date +%T)"; repo capacity run --memory=1024 -- env TRIAL="$name.py" zsh "$T/base-trial.sh" "$NEW" "$H/trial-$name" --expect=today --old="$N" "$@" 2>&1 | grep --line-buffered -vE "^Run|^\[cap|refused"; print "=== $name ended $(date +%T)" }
[[ "${1:-}" == takers ]] || one vanish-trial
one takers-trial --m16="$M16" --hub="$HUB"
