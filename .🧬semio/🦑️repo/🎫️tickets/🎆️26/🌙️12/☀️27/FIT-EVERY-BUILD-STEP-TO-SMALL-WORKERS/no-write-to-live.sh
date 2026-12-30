#!/bin/sh
# 🔐️ no-write-to-live.sh <command> <argument>...: runs a command to which the kernel refuses every write, rename and removal below the live checkout, whatever link leads there (macOS sandbox; inherited by every child). For everything that lays, fills or clears a copy with links. Refuses to start where the lock cannot be set. A process that is locked already cannot be locked again.
[ -x /usr/bin/sandbox-exec ] || { echo "no lock on this system, nothing ran"; exit 9; }
L=$(cd "$HOME/Documents/semio" && pwd -P) || exit 9
exec /usr/bin/sandbox-exec -p "(version 1)(allow default)(deny file-write* (subpath \"$L\"))" "$@"
