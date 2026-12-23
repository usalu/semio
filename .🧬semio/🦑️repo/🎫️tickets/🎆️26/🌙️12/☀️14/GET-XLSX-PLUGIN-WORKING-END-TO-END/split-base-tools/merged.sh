set -e
W="$(cd "$(dirname "$0")" && pwd)"
Z=/private/tmp/claude-501/s/738254330466/scratchpad
PY=/Users/ueli/Documents/semio/.venv/bin/python
M=$Z/split-base/merged
rm -rf "$M"; mkdir -p "$M"
cp -R "$Z/integration-7/tree" "$M/input"
cp -R "$Z/split-mutations/tree/." "$M/input/"
export SPLIT_I="$M/input" SPLIT_OUT="$M"
$PY "$W/split.py"
$PY "$W/manifests_gen.py" | grep -v "^REG"
$PY "$W/verify.py"
$PY "$W/combine.py"
