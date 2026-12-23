set -e
S=/private/tmp/claude-501/s/738254330466/scratchpad/split-mutations
Z=/private/tmp/claude-501/s/738254330466/scratchpad
rm -rf $S/combined
mkdir -p $S/combined
cp $Z/integration-7/stage.json $S/combined/
rsync -a $Z/integration-7/tree/ $S/combined/tree/
rsync -a $S/tree/ $S/combined/tree/
python3 -I $S/tools/members.py $S/combined
