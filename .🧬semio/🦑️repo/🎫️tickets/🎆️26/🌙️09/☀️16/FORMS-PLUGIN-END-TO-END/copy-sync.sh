#!/bin/sh
# 🔄️ Brings the live Forms sources into the frozen copy; everything else in the copy stays as it is: copy-sync.sh; APP overrides the folder.
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$(dirname "$0")/../../../../../../.." && pwd); APP=${APP:-/private/tmp/claude-501/formsapp}; cd "$root" || exit 2
modes='✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes'
for part in '✏️s/🔌️plugins/📋️forms' '🌎️hub/🧩️compositions/📋️forms' '✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural' '🧰️framework/🛍️products/💻️os/🔨️modules/📖️playbook'; do
  rsync -a --checksum --delete --exclude node_modules --exclude target --exclude dist --exclude Cargo.lock --exclude .cache --exclude '/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/*/🦀️.rs' "$part/" "$APP/$part/" || exit 1
done
stage=$(mktemp -d) || exit 1; trap 'rm -rf "$stage"' EXIT
for source in "$modes"/*/'🦀️.rs'; do mkdir -p "$stage/$(dirname "$source")"; cp "$source" "$stage/$source" || exit 1; done
python3 "$here/copy-layout-names.py" "$stage" || exit 1
for source in "$modes"/*/'🦀️.rs'; do mkdir -p "$APP/$(dirname "$source")"; rsync -a --checksum --no-times "$stage/$source" "$APP/$source" || exit 1; done
while read -r file; do [ -n "$file" ] || continue; mkdir -p "$APP/$(dirname "$file")"; rsync -a --checksum "$file" "$APP/$file" || exit 1; done < "$here/copy-files.txt"
for change in "$here"/copy-patches/*.patch; do
  (cd "$APP" && patch -p1 -R -f --dry-run < "$change" >/dev/null 2>&1) && continue
  (cd "$APP" && patch -p1 -N -f --dry-run < "$change" >/dev/null 2>&1) || { echo "${change##*/}: neither applied nor applicable"; exit 1; }
  (cd "$APP" && patch -p1 -N -s -f --no-backup-if-mismatch < "$change") || exit 1
done
