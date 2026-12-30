#!/bin/sh
# Applies the applied series of shell-release (with WAITING=1 also the patches still waiting in shell-release-next) and the tests of shell-release-next/tests that belong to it over an APFS clone of the release copy and runs the node graph and opening notice tests. usage: sh shell-release-next-test.sh [release] [work]
set -eu
ticket=$(cd "$(dirname "$0")" && pwd)
live=$(cd "$ticket/../../../../../../.." && pwd)
release=${1:-$HOME/.l/3f08/release27}
work=${2:-$HOME/.l/3f08/shell-next-test}
bun=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
rm -rf "$work"
mkdir -p "$work/tree" "$work/all" "$work/node_modules/@semio-tech"
cp -cR "$release/🧰️framework" "$release/✏️s" "$release/package.json" "$release/tsconfig.json" "$work/tree/"
cp "$ticket"/shell-release/*.patch "$work/all/"
mkdir -p "$work/laws"
cp "$ticket"/shell-release-next/tests/*.patch "$work/laws/"
for patch in "$ticket"/shell-release-next/*.patch; do
  [ -e "$patch" ] || continue
  if [ "${WAITING:-}" = 1 ]; then cp "$patch" "$work/all/"; else rm -f "$work/laws/$(basename "$patch")"; fi
done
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
filters="NodeGraph/ ShellHost/📣️ 📥️invocation-frames/ 📤️document-transfer-tabs/ open-window-effect/ World3dHost/"
# Files written for bun's runner are left out of vitest and run with bun.
bunned=$(grep -rl --include='*.test.ts*' 'from "bun:test"' 🧰️framework | grep -e NodeGraph/ -e ShellHost/📣️ -e 📥️invocation-frames/ -e 📤️document-transfer-tabs/ -e open-window-effect/ -e World3dHost/ || true)
excluded=$(for file in $bunned; do printf -- '--exclude=%s ' "**/$(basename "$(dirname "$file")")/$(basename "$file")"; done)
status=0
"$bun" x --no-install vitest run -c vitest.config.mjs $excluded $filters || status=$?
for file in $bunned; do "$bun" test "./$file" || status=$?; done
exit $status
