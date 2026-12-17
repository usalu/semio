#!/usr/bin/env bash
# 🧹 Lands the list-editor leftover cleanup: the live test file must still have its recorded base md5, then the copy in this folder is saved over it. Usage: land-cleanup.sh record | land
here=$(cd "$(dirname "$0")" && pwd); R=/home/deck/semio; FW=$R/🧰️framework/🔨️modules
pairs=(
"$here/list-editor-tests.rs|$FW/📡️replication/🎮️mutation/🧳️retained/🪜️list-editor/🧪️tests/🦀️.rs"
)
bases=$here/land-cleanup.bases
if [ "$1" = record ]; then : > "$bases"; for p in "${pairs[@]}"; do echo "$(md5sum "${p#*|}" | cut -c1-32) ${p#*|}" >> "$bases"; done; exit 0; fi
while read -r md5 path; do [ "$(md5sum "$path" | cut -c1-32)" = "$md5" ] || { echo "BASE MISMATCH $path"; exit 1; }; done < "$bases"
for p in "${pairs[@]}"; do cp "${p%%|*}" "${p#*|}"; done; echo landed
