#!/bin/sh
# Usage (from repo root): nest3d-build.sh <log-name> build|test [cargo args...]
T=$(cd "$(dirname "$0")" && pwd)
LOG="$T/🗑️generated/$1.log"; shift
"$T/nest-locked.sh" "$@" --manifest-path "$PWD/✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/Cargo.toml" >"$LOG" 2>&1
RC=$?
echo "exit=$RC"; grep -cE '^error' "$LOG"; grep -E '^error' "$LOG" | sort | uniq -c | head -40
exit $RC
