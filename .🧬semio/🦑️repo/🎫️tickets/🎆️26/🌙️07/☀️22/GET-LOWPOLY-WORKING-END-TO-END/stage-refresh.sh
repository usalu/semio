#!/bin/zsh
# 🔄️ Measures the drift against the fleet again and lays the newest sources over the stage, under the lane lock. Usage: stage-refresh.sh   Env: HOLD=<prefix>[:<prefix>], QUICK=1 (keep the last drift report)
here=${0:A:h}; out="$here/🗑️generated"
[ -n "${REFRESH_LOCKED:-}" ] || REFRESH_LOCKED=1 exec /usr/bin/lockf -k "$HOME/.lp/stage.lock" zsh "$0" "$@"
[ -n "${QUICK:-}" ] || python3 -u "$here/closure-drift.py" "$out/closure-drift.json" g1-m17 g1-m21 g1-server > "$out/closure-drift.txt" 2>&1 || exit 3
CLOSURE_ROOT=$HOME/.lp/stage python3 "$here/stage-sources.py" "$out/closure-drift.json" g1-m17 g1-m21 | grep -E '^turn|^still|^  '
