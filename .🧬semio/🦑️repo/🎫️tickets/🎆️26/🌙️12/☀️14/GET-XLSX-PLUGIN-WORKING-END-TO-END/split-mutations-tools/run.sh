set -e
S=/private/tmp/claude-501/s/738254330466/scratchpad/split-mutations
Z=/private/tmp/claude-501/s/738254330466/scratchpad
rm -rf $S/base $S/tree
python3 -I $S/tools/generate.py
python3 -I $S/tools/rewrite.py $S $Z/integration-7/tree $S/tree
