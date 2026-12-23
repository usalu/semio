#!/bin/sh
# Makes the standalone copy of the repo that runs the Layout playground: APFS clones only, nothing written into the live tree.
# make-app.sh            creates <app> (refuses if it exists)
# make-app.sh refresh    syncs the current live Layout sources into an existing <app>
# APP and FROZEN override the two folders.
set -eu
ROOT=$(cd "$(dirname "$0")/../../../../../../.." && pwd -P)
SCRATCH=/private/tmp/claude-501/s/133567992844/scratchpad
APP=${APP:-$SCRATCH/app}
FROZEN=${FROZEN:-$SCRATCH/frozen}
LAYOUT="✏️s/🔌️plugins/📏️layout"
cd "$ROOT"
drop_links() { find "$1" \( -name node_modules -o -name target -o -name .cache \) -prune -exec rm -rf {} +; }
if [ "${1:-}" = refresh ]; then
  [ -d "$APP/$LAYOUT" ] || { echo "no copy at $APP"; exit 2; }
  rsync -rlpgoD --checksum --delete --exclude=node_modules --exclude=.cache --exclude=target "$LAYOUT/" "$APP/$LAYOUT/"
  echo "Layout synced into $APP"
  exit 0
fi
[ ! -e "$APP" ] || { echo "$APP exists"; exit 2; }
mkdir -p "$APP/.🧬semio/🦑️repo" "$APP/✏️s/🔌️plugins"
cp -cR "$FROZEN/🧰️framework" "$APP/"
for entry in "$FROZEN"/✏️s/* "$FROZEN"/✏️s/.[!.]*; do [ ! -e "$entry" ] || [ "$(basename "$entry")" = 🔌️plugins ] || cp -cR "$entry" "$APP/✏️s/"; done
for entry in "$FROZEN"/✏️s/🔌️plugins/*; do [ "$(basename "$entry")" = 📏️layout ] || cp -cR "$entry" "$APP/✏️s/🔌️plugins/"; done
cp -cR "$LAYOUT" "$APP/$LAYOUT"
cp -cR "$FROZEN/.cargo" "$FROZEN/Cargo.toml" "$FROZEN/Cargo.lock" "$FROZEN/rust-toolchain.toml" "$FROZEN/rustfmt.toml" "$FROZEN/📋️build-owners.json" "$FROZEN/📋️project.json" "$APP/"
for entry in * .[!.]*; do
  case "$entry" in .git|.cache|.claude|.🧬semio|node_modules|✏️s|🧰️framework|.cargo|Cargo.toml|Cargo.lock|rust-toolchain.toml|rustfmt.toml|📋️build-owners.json|📋️project.json|semio_plugin_instance_dispatch*|--help) continue;; esac
  cp -cR "$entry" "$APP/"
done
for entry in .🧬semio/🦑️repo/* .🧬semio/🌐os .🧬semio/🔗space; do
  case "$entry" in */⚡️cache|*/🎫️tickets|*/🎆️26) continue;; esac
  cp -cR "$entry" "$APP/$entry"
done
drop_links "$APP"
# The one fix made live after the snapshot: component describe takes the build mode of its caller.
for file in "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts" "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🧭️closure/🟦️.ts"; do cp -c "$file" "$APP/$file"; done
git -C "$APP" init -q
find "$APP" -type l -lname "$ROOT*" -print -delete
echo "made $APP"
