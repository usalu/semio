#!/bin/sh
# 🧪️ Vitest for the a11y lane: lane-a11y-vitest.sh <file filter>...
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../../../../../../.." && pwd); cd "$root" || exit 2
python3 -I "$here/bounded.py" 590 repo tools exec --light bun -- x vitest run --config "$here/lane-a11y-vitest.config.ts" "$@" 2>&1 | grep -v "^Run \|^ *$"
