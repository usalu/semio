#!/usr/bin/env sh
set -eu
root="$(cd "$(dirname "$0")/../../../../" && pwd)"
find "$root" -type d -name "📌️important" | while IFS= read -r dir; do
  [ "$(ls -A "$dir")" = "📝️.md" ] && [ ! -s "$dir/📝️.md" ] && rm "$dir/📝️.md" && rmdir "$dir" && echo "removed $dir"
done
find "$root" -type f -name "📌️important.md" -size 0 -print -delete
