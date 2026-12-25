#!/bin/sh
# 🧷️ Takes the shell and bundler fixes found while the Forms site was tested into the frozen copy, and lets sibling tabs follow each other's saves: copy-shell-fixes.sh
set -eu
here=$(cd "$(dirname "$0")" && pwd -P); APP=${APP:-/private/tmp/claude-501/flowapp}; L=/Users/ueli/Documents/semio
F="$L/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/FORMS-PLUGIN-END-TO-END/copy-patches"; dev="🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev"
cd "$APP"
for n in 6; do patch -p1 --dry-run -s < "$F/$n.patch" && patch -p1 -s < "$F/$n.patch"; done
for f in "$dev/🚚️distribution/📇️layout.json" "$dev/🔌️vite-plugins/🔖️source-freshness/🟦️.ts"; do cp "$L/$f" "$f"; done
python3 - "$dev/🏗️builder/🌐️vite/🟦️.ts" <<'P'
import sys
p=sys.argv[1]; s=open(p).read(); old='path.relative(repoRoot, path.resolve(playDir, source)).replaceAll("\\\\", "/");\nconst distributionRollupOutput'
assert s.count(old)==1
open(p,"w").write(s.replace(old,'path.relative(repoRoot, path.resolve(playDir, source)).replaceAll("\\\\", "/").replace(/^\\.cache\\/b\\/d\\/m\\/j\\/[0-9a-f]+\\/node_modules\\//u, "node_modules/");\nconst distributionRollupOutput'))
P
python3 "$here/sibling-tab-changes.py" "$APP"
B="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🚪️io"
sed -i '' 's/^use semio_plugin::deserializer_io_entry_of;/use semio_plugin::app::deserializer_io_entry_of;/' "$B/📥️import/🦀️.rs"
sed -i '' 's/^use semio_plugin::serializer_io_entry_of;/use semio_plugin::app::serializer_io_entry_of;/' "$B/📤️export/🦀️.rs"
grep -n "io_entry_of;" "$B/📥️import/🦀️.rs" "$B/📤️export/🦀️.rs" | sed 's/.*🦀️.rs//'
