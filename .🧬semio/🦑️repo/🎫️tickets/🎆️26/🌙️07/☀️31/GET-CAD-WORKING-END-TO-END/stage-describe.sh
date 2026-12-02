#!/bin/sh
# 🛂️ Emits the freshly assembled semantic descriptor pairs of the four cad extensions and the hub through each component's `descriptor_is_fresh` test (SEMIO_DESCRIBE_EMIT_DIR), then copies each pair over the committed one.
# Usage: stage-describe.sh   (heavy native cargo through admit.sh)
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd); root=$(CDPATH= cd -- "$here/../../../../../../.." && pwd)
emit="$here/🗑️generated/describe-emit"; rm -rf "$emit"; mkdir -p "$emit"
ext="$root/✏️s/🔌️plugins/📐️cad/🧩️extensions"
for m in "$ext/🏢️aec-building:semio-s-plugin-cad-aec-building-component" "$ext/📐️spatial-shape:semio-s-plugin-cad-spatial-shape-component" "$ext/🏛️aec-building-structure:semio-s-plugin-cad-aec-structure-component" "$ext/🔥️aec-building-energy:semio-s-plugin-cad-aec-energy-component" "$root/🌎️hub:semio-hub-cad-component"; do
  dir=${m%%:*}; pkg=${m#*:}
  echo "== $pkg"
  (cd "$dir" && SEMIO_DESCRIBE_EMIT_DIR="$emit" sh "$here/admit.sh" 4096 3 sh "$here/rust-native.sh" test -p "$pkg" --lib descriptor_is_fresh) > "$here/🗑️generated/describe-$pkg.log" 2>&1; echo "exit $?"
done
find "$emit" -type f | head -30
