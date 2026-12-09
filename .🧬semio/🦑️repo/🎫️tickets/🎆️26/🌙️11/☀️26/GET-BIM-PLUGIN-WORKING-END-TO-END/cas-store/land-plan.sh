#!/bin/sh
# Prints (and with LAND=1 performs) the landing of the content-addressed set: whole files in dependency order, each swapped by one rename, then the removals of set.remove.
# Warns when a live file differs from the base recorded in set.base.sha (merge by hand first).
HERE="$(cd "$(dirname "$0")" && pwd)"; LIB="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"; BUILD="$LIB/🏗️build"
live(){ case "$1" in sealed/*) echo "$BUILD/🏛️sealed/${1#sealed/}";; build/*) echo "$BUILD/${1#build/}";; library/*) echo "$LIB/${1#library/}";; esac; }
FIRST="build/📥️source/🔏️closure/🧱️blobs/🟦️.ts build/📥️source/🔏️closure/🧱️blobs/🧬️schema/🔣️.json build/📥️source/🔏️closure/🧬️schema/🔣️.json sealed/🧬️schema/🔣️.json sealed/🔣️.json sealed/🟦️.ts build/📥️source/🔏️closure/🟦️.ts build/📥️source/🔏️closure/🍞️bun/🟦️.ts build/📥️source/🔏️closure/🟢️node/🟨️.mjs build/📥️source/🔏️closure/🏗️compiler/🟦️.ts build/📥️source/🔏️closure/🚪️command/🟦️.ts build/📥️source/🔏️closure/🚪️command/🏃️execute/🟦️.ts build/📥️source/🔏️closure/🧱️materialization/🟦️.ts sealed/🚦️trampoline/🚀️launch/🟦️.ts sealed/🚦️trampoline/🟦️.ts sealed/📥️execution/🟦️.ts sealed/📤️promotion/🟦️.ts sealed/🔁️promoter/🟦️.ts sealed/✅️verification/🏃️promote/🟦️.ts"
ORDER="$FIRST"
while IFS= read -r f; do case " $FIRST " in *" $f "*) ;; *) ORDER="$ORDER
$f";; esac; done < "$HERE/set.files"
echo "$ORDER" | tr ' ' '\n' | grep -v '^$' | while IFS= read -r f; do
  target="$(live "$f")"; src="$HERE/set/$f"
  [ -f "$src" ] || { echo "MISSING $f"; exit 1; }
  if [ -f "$target" ] && ! cmp -s "$src" "$target"; then
    base="$(grep -F "  $f" "$HERE/set.base.sha" | cut -d' ' -f1)"; cur="$(shasum -a 256 "$target" | cut -d' ' -f1)"
    [ -z "$base" ] || [ "$base" = "$cur" ] || echo "LIVE CHANGED since the set was derived: $f (merge by hand)"
  fi
  if [ "$LAND" = "1" ]; then mkdir -p "$(dirname "$target")"; cp "$src" "$target.landing" && mv "$target.landing" "$target" && echo "landed $f"; else echo "would land $f"; fi
done
while IFS= read -r f; do
  [ -n "$f" ] || continue; target="$(live "$f")"; [ -e "$target" ] || continue
  if [ "$LAND" = "1" ]; then rm "$target" && echo "removed $f"; else echo "would remove $f"; fi
done < "$HERE/set.remove"
