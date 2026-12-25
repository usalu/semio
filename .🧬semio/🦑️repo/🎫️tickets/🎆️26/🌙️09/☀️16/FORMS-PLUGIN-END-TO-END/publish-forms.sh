#!/bin/sh
# 📤️ Publishes the built Forms site into its GitHub Pages checkout; `--dry-run` only lists what would be written, replaced and removed. It never runs git: publish-forms.sh [--dry-run] [checkout]
here=$(cd "$(dirname "$0")" && pwd -P); root=$(cd "$here/../../../../../../.." && pwd -P); APP=${APP:-/private/tmp/claude-501/formsapp}
dry=; [ "${1:-}" != --dry-run ] || { dry=--dry-run; shift; }
target=${1:-/Users/ueli/Documents/forms.semio-tech.com}
dist="$APP/.cache/b/p/m/vite/release/$(printf 'os-dev:forms:react' | shasum -a 256 | cut -c1-16)/out"
[ -f "$dist/index.html" ] || { echo "no built site in $dist, run site-chain-copy.sh"; exit 1; }
cd "$root/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript" || exit 2
exec repo ./📜️script.ts static-site forms "$dist" "$target" $dry
