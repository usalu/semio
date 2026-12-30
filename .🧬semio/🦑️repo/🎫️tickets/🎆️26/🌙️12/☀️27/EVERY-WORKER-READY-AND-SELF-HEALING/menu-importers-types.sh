#!/bin/zsh
export SEMIO_LAND_RUST_REMOTE=never
export SEMIO_LAND_REMOTE=never
# Type check of the live files that import editor-input/menu.ts, and of the file itself.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
E="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements"
F=("${(@f)$(grep -rl 'editor-input/menu' $E --include='*.ts' --include='*.tsx')}")
print -l -- $F; nice -n 15 repo typecheck --language en -- $F "$E/⌨️editor-input/menu.ts"; a=$?
echo "importer types exit $a"; exit $a
