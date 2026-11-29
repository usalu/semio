#!/bin/zsh
# ⏭️ Runs a script of this folder once a run of `q.sh` has ended (at most eight hours of waiting), so that never more than two requests of this lane stand in the memory queue: after.sh <run name> <script> <args…>
source "${0:A:h}/env.sh"
timeout 28800 zsh -c "until grep -qs ' $1 exit ' '$GEN/log/runs.txt'; do sleep 20; done" || exit 1
zsh "$X/$2" "${@:3}"
