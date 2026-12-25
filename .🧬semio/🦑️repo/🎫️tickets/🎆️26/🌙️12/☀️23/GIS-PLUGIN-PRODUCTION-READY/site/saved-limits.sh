#!/bin/sh
# 🗄️ Puts the committed read limits of saved documents back into the frozen copy: with the new ones of the live tree (HistoryReadLimits::DOCUMENT) loading a document stalls at its second member. Run it after every clone of the gis plugin. Usage: saved-limits.sh
cd "$(dirname "$0")/../../../../../../../.." || exit 1
for file in "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🧩️map-composition/🦀️.rs" "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🦀️.rs"; do
  git show "HEAD:$file" | cmp -s - "$HOME/.g/gis/$file" || { git show "HEAD:$file" > "$HOME/.g/gis/$file.new" && mv "$HOME/.g/gis/$file.new" "$HOME/.g/gis/$file" && echo "restored $file"; }
done
