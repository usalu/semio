#!/usr/bin/env bash
# Runs the remote-cache test files from line $1 to line $2 of the sorted file list, one bun test per file, appending "pass fail file" rows to 🗑️generated/cache/suites-final.txt.
set -u
here="$(cd "$(dirname "$0")" && pwd)"
area="$here/../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache"
out="$here/🗑️generated/cache/suites-final.txt"
cd "$area"
find . -path '*🧪️tests*' -name '🟦️.ts' -not -path '*🧫️*' | sort | sed -n "$1,$2p" | while read -r file; do
 row=$(bun test "$file" --timeout 300000 2>&1 | grep -E "^ *[0-9]+ (pass|fail)$" | tr -s ' \n' ' ')
 echo "$row $file" >> "$out"
done
