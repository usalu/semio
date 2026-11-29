#!/bin/zsh
# 🚦️ One stream of queue requests of the lane, one after the other, so that never more than the streams started run at once: seq.sh <wait-for run name or -> then lines of `<megabytes> <timeout> <name> <script> <args…>` on stdin; each waits for the one before it, the first for the named run (at most six hours).
source "${0:A:h}/env.sh"
[[ "$1" == - ]] || timeout 21600 zsh -c "until grep -qs ' $1 exit ' '$GEN/log/runs.txt'; do sleep 20; done"
while read -r line; do [[ -n "$line" ]] && zsh "$A/q.sh" ${=line}; done
