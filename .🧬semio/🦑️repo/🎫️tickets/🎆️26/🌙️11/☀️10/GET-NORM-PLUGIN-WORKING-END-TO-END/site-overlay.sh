#!/bin/sh
# 🩹️ site-overlay.sh: writes site-overlay.patch, the norms site product and its changes to the play site as a diff from ~/norm-frozen to ~/norms-web, the tree the site is built and checked in; site-tree.sh applies it to a fresh tree. The display patches (site-display-faults-*.patch) stay separate.
# @see ./static-site-plan-2026-12-24.md
set -eu
here=$(cd "$(dirname "$0")" && pwd)
frozen=${SITE_FROZEN:-$HOME/norm-frozen}
cd "${SITE_TREE:-$HOME/norms-web}"
: > "$here/site-overlay.patch"
{ find '🏢️semio-tech/📕️norms' -name node_modules -prune -o -type f -size +0 -print
  for file in '🟦️.tsx' '⚛️play-shell.tsx' '🏠️play-landing.tsx' '🏗️builder/🌐️vite/🟦️.ts' '🧪️tests/🧪️playpanecoverage/🟦️.ts'; do echo "🏢️semio-tech/🎡️play/$file"; done
  echo '🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🪝️playground-stubs/🟦️.ts'
  R='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine'; E="$R/🧱️elements"
  echo "$E/🐚️Shell/🔒️boot-and-locks/🟦️.ts"; echo "$E/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx"
  for file in '🖼️canvas-footer/🟦️.tsx' '🖼️canvas-footer/🟠️footer-items/🟦️.tsx' '✅️check-in-sync/🟦️.tsx' '✅️check-in-sync/🔸️auto-checkin-scheduler/🟦️.tsx'; do echo "$E/🏛️ShellHost/$file"; done
  for file in '🎓️introduction-and-os-commands' '🔐️boot-locks-and-defaults'; do echo "$R/🧪️tests/🔒️shell-option-locks/$file/🟦️.ts"; done
} | while IFS= read -r file; do old="$frozen/$file"; [ -f "$old" ] || old=/dev/null; diff -u -L "a/$file" -L "b/$file" "$old" "$file" >> "$here/site-overlay.patch" || [ $? -eq 1 ]; done
# 🔒️ The frozen root lock misses one edge of semio-plugin-testing-caller, which refuses every --locked build of the node graph and the fonts.
awk '/^name = /{own=$3=="\"semio-plugin-testing-caller\""} own&&$0==" \"semio-ui-contract-values\","&&last!=" \"semio-ui-contract\","{print " \"semio-ui-contract\","} {print; last=$0}' "$frozen/Cargo.lock" |
  diff -u -L a/Cargo.lock -L b/Cargo.lock "$frozen/Cargo.lock" - >> "$here/site-overlay.patch" || [ $? -eq 1 ]
echo "$(grep -c '^+++ ' "$here/site-overlay.patch") files in site-overlay.patch"
