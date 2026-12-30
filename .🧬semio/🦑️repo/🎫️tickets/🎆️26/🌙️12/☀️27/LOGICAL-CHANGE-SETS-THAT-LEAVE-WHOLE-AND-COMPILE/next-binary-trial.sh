#!/bin/zsh
# usage: next-binary-trial.sh <stage> <log folder> <out folder>; one hub slot. Release build of the program of the stage into <out folder>/repo, then base-trial.sh (all cases, --expect=repaired) in its own sandbox. Installs, publishes and seals nothing.
STAGE=$1 LOGS=$2 OUT=${3:A}; T=${0:A:h}; mkdir -p $OUT
CAP_SECONDS=2400 zsh $T/next-binary-run.sh $LOGS/trial-build.log repo stage cargo $HOME/.local/share/semio/$STAGE --store=shared --configuration=release -- build --locked -p semio-framework-repo-cli --bin repo --message-format=json-render-diagnostics || exit $?
file=$(python3 -I -c 'import json,sys
found=""
for line in open(sys.argv[1],encoding="utf8",errors="replace"):
    if "\"compiler-artifact\"" not in line: continue
    try: row=json.loads(line[line.index("{"):])
    except ValueError: continue
    if (row.get("executable") or "").endswith("/repo"): found=row["executable"]
print(found)' $LOGS/trial-build.log)
[[ -f $file ]] || { echo "no program named in $LOGS/trial-build.log"; exit 1; }
cp $file $OUT/repo && shasum -a 256 $OUT/repo || exit 1
cd /Users/ueli/Documents/semio && SEMIO_LANGUAGE=en repo capacity run --memory=1024 -- zsh $T/base-trial.sh $OUT/repo /private/tmp/claude-501/s/674122053150/scratchpad/base-trial-$$ --expect=repaired > $LOGS/trial.log 2>&1; code=$?
grep -E "as expected|DIFFERS|^case|refused:|NOT|trial stopped|daemons ended" $LOGS/trial.log | cut -c1-260; echo "trial ended with $code"; exit $code
