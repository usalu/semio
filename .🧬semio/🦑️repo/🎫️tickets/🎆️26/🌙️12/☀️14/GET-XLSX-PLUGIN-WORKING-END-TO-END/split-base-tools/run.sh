set -e
cd "$(dirname "$0")"
HERE="$(pwd)"
PY=/Users/ueli/Documents/semio/.venv/bin/python
$PY -I split.py
$PY -I manifests_gen.py | grep -v "^REG" 
$PY -I verify.py
$PY -I combine.py
cd /Users/ueli/Documents/semio
repo tools exec --light bun -- "$HERE/limits.ts" /private/tmp/claude-501/s/738254330466/scratchpad/split-base/combined 2>&1 | grep -v "^Run "
