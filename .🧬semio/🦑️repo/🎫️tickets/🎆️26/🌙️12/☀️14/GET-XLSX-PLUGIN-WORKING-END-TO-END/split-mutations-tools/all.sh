set -e
S=/private/tmp/claude-501/s/738254330466/scratchpad/split-mutations
R=/Users/ueli/Documents/semio
X="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx"
cd $S
bash tools/run.sh
bash tools/combine.sh
mkdir -p "$S/mirror/$X"
rsync -a --delete "$R/$X/" "$S/mirror/$X/"
rsync -a "$S/combined/tree/$X/" "$S/mirror/$X/"
python3 -I tools/paths.py | sort -u
cd $R
repo tools exec --light bun -- $S/tools/measure.ts 2>&1 | grep -v '^F\|^Run' > $S/sizes.txt
cat $S/sizes.txt
.venv/bin/python -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/compile-rules-check.py" $S/combined 2>&1 | grep '^ERROR\|errors'
.venv/bin/python -I $S/tools/locks.py > $S/locks/report.txt 2>&1
grep -c '+row' $S/locks/report.txt
