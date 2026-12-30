#!/bin/sh
# 🧪️ Builds the harness tree of the interim site's series on the sealed capture (main patches of site-int.sh plus their tests) in an APFS clone; the suites are run by site-int-test.py. usage: sh site-int-test.sh [capture] [work]
set -eu
ticket=$(cd "$(dirname "$0")" && pwd)
live=$(cd "$ticket/../../../../../../.." && pwd)
release=${1:-$HOME/.l/3f08/c/7bc6452f715a}
work=${2:-$HOME/.l/3f08/int-test}
bun=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
rm -rf "$work"
mkdir -p "$work/tree" "$work/all" "$work/node_modules/@semio-tech"
cp -cR "$release/🧰️framework" "$release/✏️s" "$release/package.json" "$release/tsconfig.json" "$work/tree/"
"$ticket/site-int.sh" series >/dev/null
cp "$ticket"/🗑️generated/series-int/*.patch "$work/all/"
mkdir -p "$work/laws"
cp "$ticket"/shell-release-next/tests/*.patch "$work/laws/"
rm -f "$work/laws"/44-* "$work/laws"/50-*
chmod -R u+w "$work/tree"
cat > "$work/apply.ts" <<JS
import { cpSync } from "node:fs";
import { overlayPatches } from "$live/🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🩹️patches/🟦️.ts";
for (const patches of ["$work/all", "$work/laws"]) {
  overlayPatches({ judged: "$work/tree", live: "$live", patches, overlay: "$work/overlay" });
  cpSync("$work/overlay", "$work/tree", { recursive: true });
}
JS
"$bun" "$work/apply.ts"
for entry in "$live"/node_modules/*; do [ "$(basename "$entry")" = "@semio-tech" ] || ln -s "$entry" "$work/node_modules/"; done
ln -s "$live/node_modules/.bin" "$work/node_modules/.bin"
for entry in "$live"/node_modules/@semio-tech/*; do
  target=$(readlink "$entry")
  inside="$work/tree/${target#"$live"/}"
  [ -d "$inside" ] && target=$inside
  ln -s "$target" "$work/node_modules/@semio-tech/$(basename "$entry")"
done
ln -s ../node_modules "$work/tree/node_modules"
echo 'export default { esbuild: { jsx: "automatic" }, server: { fs: { allow: ["/"] } }, test: { include: ["**/*.{test,spec}.?(c|m)[jt]s?(x)", "**/🧪️tests/**/🟦️.ts?(x)"], environment: "jsdom", pool: "forks", maxWorkers: 1, testTimeout: 60000 } };' > "$work/tree/vitest.config.mjs"
cd "$work/tree"
