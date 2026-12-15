#!/bin/sh
# 🛡️ re-restores the gateway-critical files that stale replica copies keep reverting (from git HEAD or a kept good copy), logging every restore
cd /Users/ueli/Documents/semio
T="$OLDPWD"; LOG="$T/🗑️generated/stale-guard.txt"
check(){ grep -q "$2" "$1" || { if [ -n "$3" ]; then cp "$3" "$1"; else git show HEAD:"$1" > "$1"; fi; echo "$(date +%H:%M:%S) restored $1" >> "$LOG"; }; }
while :; do
 check "🧰️framework/🔨️modules/🚪️io/💾️binary/📸️snapshot/🦀️.rs" "fn decode_pack_from_source"
 check "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/📥️paged-parent.rs" "require_current_document: bool"
 check "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📈️grow/🟦️.ts" "class NativeImageGrowBusyV1" "$T/🗑️generated/flight67-backup/good/grow.ts"
 sleep 20
done
