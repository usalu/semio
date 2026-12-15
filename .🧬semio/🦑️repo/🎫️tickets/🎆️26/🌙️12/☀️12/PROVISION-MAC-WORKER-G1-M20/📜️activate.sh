#!/bin/bash
set -euo pipefail
[ "$(id -u)" = "$(id -u ueli)" ] || { printf '%s\n' 'Run as ueli, without sudo.' >&2; exit 1; }
base="$(cd "$(dirname "$0")" && pwd)"
worktree=/Users/ueli/Documents/semio
[ -r "$worktree/.cache/f/machine.json" ] || { printf '%s\n' 'The worker has not joined yet.' >&2; exit 1; }
/Users/ueli/.local/bin/node -e 'const fs=require("fs");const m=JSON.parse(fs.readFileSync(process.argv[1],"utf8"));if(m.originId!=="g1-m20"||m.groupId!=="g1"||m.storeRoot!=="/Volumes/semio-store")process.exit(1)' "$worktree/.cache/f/machine.json"
mount | grep -F '192.168.178.70:/Users/Shared/semio-store on /Volumes/semio-store ' >/dev/null
[ -x /usr/local/bin/repo ]
for role in replica compact; do
  source="$base/🗑️generated/$role.plist"
  target="$HOME/Library/LaunchAgents/tech.semio.fleet.$role.plist"
  plutil -lint "$source" >/dev/null
  if [ -e "$target" ] && ! cmp -s "$source" "$target"; then printf '%s\n' "A different $target already exists; leaving it unchanged." >&2; exit 1; fi
done
mkdir -p "$HOME/Library/LaunchAgents" "$HOME/Library/Logs"
for role in replica compact; do
  target="$HOME/Library/LaunchAgents/tech.semio.fleet.$role.plist"
  install -m 644 "$base/🗑️generated/$role.plist" "$target"
  if ! launchctl print "gui/$(id -u)/tech.semio.fleet.$role" >/dev/null 2>&1; then launchctl bootstrap "gui/$(id -u)" "$target"; fi
done
launchctl kickstart -k "gui/$(id -u)/tech.semio.fleet.replica"
printf '%s\n' 'Replica and compaction agents are loaded; verify replica and fleet health.'
