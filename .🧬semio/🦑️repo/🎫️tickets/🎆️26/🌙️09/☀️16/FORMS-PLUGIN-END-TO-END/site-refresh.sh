#!/bin/sh
# 🔄️ Brings the sources of the Forms copy up to the live tree and applies the raster site patches again; its cache, modules and the sources synced by hand (hub, forms, playbook) stay: site-refresh.sh
root=/Users/ueli/Documents/semio; APP=${APP:-/private/tmp/claude-501/formsapp}; R="$root/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END"
[ -d "${APP:?}/🧰️framework" ] || { echo "$APP is not a copy"; exit 2; }
for part in "🧰️framework" "✏️s" "🏢️semio-tech"; do
  rsync -a --exclude=node_modules --exclude=target --exclude=.cache --exclude='.🧾️store' --exclude='🔌️plugins/📋️forms' --exclude='🔌️plugins/📖️playbook' "$root/$part/" "$APP/$part/" || exit 1
done
cp "$root/package.json" "$root/bun.lock" "$root/tsconfig.json" "$APP/"
cd "$APP" || exit 2
for p in skip-wasm-opt-on-l2 transpile-receipt-optimization-on-l2n static-site-shell-on-l2 static-blob-want-on-l2; do
  if patch -p1 -f -N --dry-run < "$R/$p.patch" >/dev/null 2>&1; then patch -p1 -f -N < "$R/$p.patch" >/dev/null; echo "applied $p"; else echo "NOT applied $p"; fi
done
echo "refreshed; the hub workspace and its lock are the copy's own"
