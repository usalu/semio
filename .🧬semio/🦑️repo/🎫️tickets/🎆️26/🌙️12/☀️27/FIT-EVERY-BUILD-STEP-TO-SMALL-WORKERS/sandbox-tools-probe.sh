#!/bin/sh
# 🔬️ Whether the two questions of the emergency clean-up get an answer inside the sandbox. Reads only.
s=$(date +%s); /usr/sbin/lsof -n -P -Fpcfn > /dev/null 2>&1; echo "lsof exit $? after $(( $(date +%s) - s )) s"
s=$(date +%s); /usr/bin/hdiutil info -plist > /dev/null 2> "$TMPDIR/h.err"; echo "hdiutil exit $? after $(( $(date +%s) - s )) s: $(sed 's/.*: \([^:]*: [^:]*\)$/\1/' "$TMPDIR/h.err")"
