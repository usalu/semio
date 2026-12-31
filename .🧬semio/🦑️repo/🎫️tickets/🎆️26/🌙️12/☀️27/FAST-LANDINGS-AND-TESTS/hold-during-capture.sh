#!/bin/zsh
# ⏸️ hold-during-capture.sh <seconds> <pid of a waiting copy of ours>...: pauses exactly these processes (SIGSTOP) while a would-promote computes, lets them go on while it lays its copy (it has the first place there) and at the end. Every pid is checked against its start time, so a number used again is never touched.
end=$(( $(date +%s) + $1 )); shift; typeset -A born; for p in "$@"; do born[$p]="$(ps -o lstart= -p $p)"; done; held=
each() { for p in ${(k)born}; do [ -n "$born[$p]" ] && [ "$(ps -o lstart= -p $p)" = "$born[$p]" ] && kill -$1 $p; done; }
trap 'each CONT' EXIT INT TERM
while [ $(date +%s) -lt $end ]; do
 if pgrep -f 'bun .*would-promote-capture[.]ts' >/dev/null; then [ -z "$held" ] && { each STOP; held=1; echo "$(date +%T) held: ${(k)born}"; }
 elif [ -n "$held" ]; then each CONT; held=; echo "$(date +%T) go on"; fi; sleep 2; done
