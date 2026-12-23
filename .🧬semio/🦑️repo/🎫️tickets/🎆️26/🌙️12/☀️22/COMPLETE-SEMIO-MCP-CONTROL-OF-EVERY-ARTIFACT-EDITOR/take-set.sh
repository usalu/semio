#!/bin/sh
# 📦️ Freezes the pair built last into .cache/native-mcp/sets/<number> (gateway, note model, location file, catalog, README) and runs edit.mjs on exactly that pair: sh take-set.sh <number>
# A set is verified when the run shows no ERR line; only then: ln -sfn sets/<number>/gateway .cache/native-mcp/gateway-live
cd /Users/ueli/Documents/semio || exit 1
n="$1"; [ -n "$n" ] || { echo "usage: sh take-set.sh <number>"; exit 2; }
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
C="$PWD/.cache/native-mcp"; S="$C/sets/$n"; SOURCE="$C/src"
[ ! -e "$S" ] || { echo "error: set $n exists"; exit 1; }
mkdir -p "$S"
cp "$C/gateway-built" "$S/gateway" || exit 1
cp -R "$C/local-models/note" "$S/note" || exit 1
cp -R "$SOURCE/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated" "$S/catalog" || exit 1
sed "s|$C/local-models/note|$S/note|g" "$C/local-models/note/location.local-test.json" > "$S/note/location.local-test.json"
version="$(sed -n 's/^pub const CHANNEL_VERSION: u32 = \([0-9]*\);.*/\1/p' "$SOURCE/🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🦀️.rs")"
printf '# Set %s\n\n- Taken: %s\n- App channel version: %s\n- Contents: `gateway`, `note/` (location file `note/location.local-test.json`), `catalog/`\n- Run: `bun|node edit.mjs <workspace> %s/note/location.local-test.json %s/catalog %s/gateway`\n' "$n" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$version" "$S" "$S" "$S" > "$S/README.md"
[ "$version" != 26 ] || printf '%s\n' '- Warning: note models built before 2026-12-23 12:50 also say version 26 but lack the guest `revision` state part; they look compatible and are not. Kept as the test case of the "model too old" error: `.cache/native-mcp/kept-models/note-26-old`' >> "$S/README.md"
N="$(ls -d "$HOME"/.local/share/semio/node/*/bin/node | head -1)"
out="$PWD/$T/🗑️generated/sets/$n"; mkdir -p "$out"
"$N" "$T/🗑️generated/mcp/edit.mjs" "$out/ws" "$S/note/location.local-test.json" "$S/catalog" "$S/gateway" > "$out/edit.txt" 2>&1
errors="$(grep -c ' ERR ' "$out/edit.txt")"
printf '%s\n' "- edit.mjs: $(grep -c ' ok ' "$out/edit.txt") calls ok, $errors refused (output: the ticket's generated sets/$n/edit.txt)" >> "$S/README.md"
ls "$C/sets" | sort -n | awk '{ name[NR] = $0 } END { for (i = 1; i <= NR - 2; i++) print name[i] }' | while read -r old; do rm -rf "$C/sets/$old"; done
cat "$S/README.md"
