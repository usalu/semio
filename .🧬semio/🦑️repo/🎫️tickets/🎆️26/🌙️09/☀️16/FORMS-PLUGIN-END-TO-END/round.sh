#!/bin/sh
# 🔁️ One compile round of the frozen copy with the current live forms sources, errors printed: round.sh <log-name> <build|check|test> <prototype|release> <manifest> <cargo arguments>...
here=$(cd "$(dirname "$0")" && pwd -P); sh "$here/copy-sync.sh" >/dev/null
sh "$here/copy-build.sh" "$@" >/dev/null 2>&1; log="$here/🗑️generated/rust/$1.log"; grep -a '^EXIT' "$log"; [ "$2" != test ] || grep -aE '^test result|^test .*FAILED|panicked at' "$log" | sort | uniq -c | head -40 | cut -c1-200; python3 "$here/errors.py" "$log" 13 60 | cut -c1-270
