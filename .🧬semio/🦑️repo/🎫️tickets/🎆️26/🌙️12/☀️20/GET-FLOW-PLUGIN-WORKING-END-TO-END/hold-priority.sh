#!/bin/sh
# 🥇️ Keeps the newest waiting build of this ticket first in the memory queue until a log shows its first crate: hold-priority.sh <log> <text-in-command>
here=$(cd "$(dirname "$0")" && pwd)
until grep -aqE '^ *(Compiling|Checking)|^EXIT' "$1"; do sh "$here/prioritize-cargo.sh" "$2" >/dev/null 2>&1; sleep 5; done
echo "started $(date '+%H:%M:%S')"
