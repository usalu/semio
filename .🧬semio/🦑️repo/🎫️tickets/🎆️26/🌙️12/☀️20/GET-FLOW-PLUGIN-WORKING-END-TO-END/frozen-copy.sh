#!/bin/sh
# 🧊️ Clones the sources into a copy that no other machine edits; half-delivered changes are repaired inside the copy: frozen-copy.sh; APP overrides the folder. APFS clones only, nothing is written into the live tree.
set -u
here=$(cd "$(dirname "$0")" && pwd -P); root=/Users/ueli/Documents/semio; cd "$root" || exit 2
APP=${APP:-/private/tmp/claude-501/flowapp}
[ ! -e "$APP" ] || { echo "$APP exists"; exit 2; }
mkdir -p "$APP/.🧬semio/🦑️repo"
for entry in * .[!.]*; do
  case "$entry" in .git|.cache|.claude|.nx|.🧬semio|node_modules|semio_plugin_instance_dispatch*|--help|--) continue;; esac
  cp -cR "./$entry" "$APP/" 2>/dev/null
done
for entry in .🧬semio/🦑️repo/* .🧬semio/🌐os .🧬semio/🔗space; do
  case "$entry" in */⚡️cache|*/🎫️tickets) continue;; esac
  [ -e "$entry" ] && cp -cR "$entry" "$APP/$entry" 2>/dev/null
done
find "$APP" \( -name node_modules -o -name target -o -name .cache \) -prune -exec rm -rf {} + 2>/dev/null
find "$APP" -type l -lname "$root*" -delete
git -C "$APP" init -q
echo "$(date '+%T') made $APP"
