set -eu
P="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/production"
M=🧰️framework/🛍️products/💻️os/🔨️modules
E="$M/📺️renderer/🧑‍🎨engine/🧱️elements"
out="$P/next-page/60-last-picture.patch"
files=(
 "$E/🌐️World3dHost/🧬️schema/🖼️last-picture/🔣️.json"
 "$E/🌐️World3dHost/🧫️fixtures/🖼️last-picture.json"
 "$E/🌐️World3dHost/🧪️tests/🖼️last-picture/🟦️.test.tsx"
 "$E/🌐️World3dHost/🖼️last-picture/🟦️.ts"
 "$E/🌐️World3dHost/🖼️last-picture/🟦️.tsx"
 "$E/🌐️World3dHost/🖼️last-picture/🪞️shown/🟦️.ts"
 "$E/🌐️World3dHost/🟦️.tsx"
 "$E/🏛️ShellHost/🟦️.tsx"
 "$E/🏛️ShellHost/🛟️browser-recovery/🟦️.tsx"
 "$E/🏛️ShellHost/🗄️shell-uri-documents/🟠️close-document/🟦️.ts"
 "$M/🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts"
 "$M/🏪️store/👷️worker/📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts"
)
: > "$out"
for f in "${files[@]}"; do
  old="$HOME/.sbc/w/$f"; [ -e "$old" ] || old=/dev/null
  diff -u --label "$([ "$old" = /dev/null ] && echo /dev/null || echo "a/$f")" --label "b/$f" "$old" "$HOME/.sbcp/w/$f" >> "$out" || [ $? = 1 ]
done
wc -l "$out"
dry=$(mktemp -d)
for f in "${files[@]}"; do [ -e "$HOME/.sbc/w/$f" ] && { mkdir -p "$dry/$(dirname "$f")"; cp "$HOME/.sbc/w/$f" "$dry/$f"; }; done
(cd "$dry" && patch -p1 --dry-run < "$out" && patch -p1 -s < "$out") 
for f in "${files[@]}"; do cmp "$dry/$f" "$HOME/.sbcp/w/$f"; done
echo "dry run clean, result equal"; rm -rf "$dry"
