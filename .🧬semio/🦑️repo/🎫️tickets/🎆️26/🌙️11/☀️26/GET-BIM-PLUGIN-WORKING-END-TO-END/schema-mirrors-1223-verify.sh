#!/bin/sh
# 🔁️ Regenerates the mirrors from the pristine base and runs every check.
set -e
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"; L=/Users/ueli/Documents/semio
A='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any'
O="${1:?overlay directory}"
mkdir -p "$G" "$O/$A"
python3 -I "$T/schema-mirrors-1223.py"
python3 -I "$T/schema-mirrors-1223-check.py"
python3 -I "$T/schema-mirrors-1223-idl.py"
python3 -I "$T/schema-mirrors-1223-fixtures.py"
rsync -a --include='*/' --include='*.ts' --include='*.json' --exclude='*' "$HOME/.frz/features1223/$A/" "$O/$A/"
(cd "$O" && "$L/node_modules/.bin/tsc" -p tsconfig.json) && echo "tsc OK"
node --experimental-strip-types --no-warnings "$T/schema-mirrors-1223-roundtrip.mjs" "$O" "$G/mirrors-rows.json"
python3 -I "$T/schema-mirrors-1223-rows.py" "$G/mirrors-rows.json"
