#!/bin/zsh
# 🧪️ Runs the admitted repo cargo test over the staged xlsx workspace; usage: codex-stage-cargo.sh <log> <cargo args...>
L="$1"; shift
cd "/Users/ueli/Documents/semio/.cache/b/tmp/codex-stage/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx" || exit 1
repo cargo --store=shared --configuration=prototype -- "$@" > "$L" 2>&1
echo "EXIT $?" >> "$L"
