#!/bin/sh
# 🧩️ Assembles Z/integration-8 from Z/integration-7, the mutations split and the base split, carried to the live tree, with its XLSX lock, and checks it. Writes only Z/integration-8 and Z/integration-8-work. Usage: sh assemble.sh
set -e
D="$(cd "$(dirname "$0")" && pwd)"
T="$D/.."
R="$(cd "$T/../../../../../../.." && pwd)"
Z=/private/tmp/claude-501/s/738254330466/scratchpad
W=$Z/integration-8-work
S=$Z/integration-8
PY="$R/.venv/bin/python"
cd "$R"
rm -rf "$W" "$S"
mkdir -p "$W/mutations/tools" "$W/input" "$W/split"
for f in generate.py rewrite.py owners.json; do sed "s#Z + '/split-mutations'#'$W/mutations'#; s#'$Z/split-mutations'#'$W/mutations'#" "$T/split-mutations-tools/$f" > "$W/mutations/tools/$f"; done
M="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations"
mkdir -p "$W/mutations/eff"
cp -R "$M/." "$W/mutations/eff/"
cp -R "$Z/integration-7/tree/$M/." "$W/mutations/eff/"
"$PY" -I "$W/mutations/tools/generate.py" > "$W/mutations.log"
"$PY" -I "$W/mutations/tools/rewrite.py" "$W/mutations" "$Z/integration-7/tree" "$W/mutations/tree" >> "$W/mutations.log"
cp -R "$Z/integration-7/tree/." "$W/input/"
cp -R "$W/mutations/tree/." "$W/input/"
"$PY" -I "$D/fixes.py" "$W/input" > "$W/fixes.log"
export SPLIT_I="$W/input" SPLIT_OUT="$W/split"
"$PY" "$T/split-base-tools/split.py" > "$W/split.log"
"$PY" "$T/split-base-tools/manifests_gen.py" >> "$W/split.log"
"$PY" -I "$D/compose.py" "$Z/integration-7" "$W" "$S"
"$PY" -I "$T/rebase-stage.py" "$S" --write | grep -v NOBASE > "$W/rebase.log" || true
"$PY" -I "$D/resolve.py" "$S" "$W/rebase.log"
"$PY" -I "$D/lock.py" "$S" "$W"
sh "$D/check.sh"
