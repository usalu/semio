#!/bin/sh
# 🟦️ Brings only the carried TypeScript, CSS and JSON framework files into the copy, no forms sources, so that the staged component stays valid: sync-ts.sh
here=$(cd "$(dirname "$0")" && pwd -P); root=$(cd "$here/../../../../../../.." && pwd); APP=${APP:-/private/tmp/claude-501/formsapp}; cd "$root" || exit 2
grep -v '🦀️.rs$\|📋️forms/' "$here/copy-files.txt" | sort -u | while read -r file; do [ -n "$file" ] || continue; cmp -s "$file" "$APP/$file" && continue; mkdir -p "$APP/$(dirname "$file")"; rsync -a --checksum "$file" "$APP/$file" && echo "$file" | tail -c 110; done
