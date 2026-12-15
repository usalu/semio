#!/bin/bash
set -euo pipefail
[ "$(id -u)" = 0 ] || { printf '%s\n' 'Run this script with sudo.' >&2; exit 1; }
base="$(cd "$(dirname "$0")" && pwd)"
source_plist="$base/🗑️generated/store-mount.plist"
target_plist=/Library/LaunchDaemons/tech.semio.fleet.store-mount.plist
launcher=/Users/ueli/.local/share/semio/launcher/bin/repo
[ "$(shasum -a 256 "$source_plist" | awk '{print $1}')" = 3a0f4c7f04772150f270ddd942597111a8a5577d874c01dddaa81f6bb0b951b5 ]
[ -x "$launcher" ]
if [ -e "$target_plist" ] && ! cmp -s "$source_plist" "$target_plist"; then printf '%s\n' 'A different fleet mount service already exists; leaving it unchanged.' >&2; exit 1; fi
if [ -e /usr/local/bin/repo ] || [ -L /usr/local/bin/repo ]; then [ "$(readlink /usr/local/bin/repo || true)" = "$launcher" ] || { printf '%s\n' 'A different /usr/local/bin/repo already exists; leaving it unchanged.' >&2; exit 1; }; fi
install -d -m 755 /Volumes/semio-store /usr/local/bin
[ -L /usr/local/bin/repo ] || ln -s "$launcher" /usr/local/bin/repo
install -o root -g wheel -m 644 "$source_plist" "$target_plist"
if ! launchctl print system/tech.semio.fleet.store-mount >/dev/null 2>&1; then launchctl bootstrap system "$target_plist"; fi
launchctl kickstart -k system/tech.semio.fleet.store-mount
for attempt in {1..30}; do
  if mount | grep ' on /Volumes/semio-store '; then exit 0; fi
  sleep 1
done
printf '%s\n' 'The mount service did not mount the store within 30 seconds.' >&2
exit 1
