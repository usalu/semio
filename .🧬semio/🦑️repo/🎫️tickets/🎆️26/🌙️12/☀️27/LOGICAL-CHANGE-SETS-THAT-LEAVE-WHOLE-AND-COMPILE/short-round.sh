#!/bin/zsh
# usage: short-round.sh <log folder> <round>; through hub-slot.py. The new and affected engine scenarios on next-binary-rounds-stage (another with STAGE=<name>, other test packages with PACKAGES="-p <crate> …"), change tracking on, no proof; the log starts with the checksum of the stage tree.
LOGS=$1 ROUND=$2 T=${0:A:h}; S=$HOME/.local/share/semio/${STAGE:-next-binary-rounds-stage}; mkdir -p $LOGS; export SEMIO_REPO_SELF_REINSTALL=off
sum=$(cd $S/tree && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 shasum -a 256 | shasum -a 256 | cut -c1-16)
echo "round $ROUND, stage tree $sum, $(date +%T)" | tee $LOGS/round-$ROUND.sum
QUICK=1 CAP_SECONDS=${CAP_SECONDS:-1800} zsh $T/next-binary-run.sh $LOGS/round-$ROUND.log repo stage cargo $S --store=shared --configuration=prototype -- test --locked --no-run --message-format=json-render-diagnostics ${=PACKAGES:--p semio-framework-replica-engine -p semio-framework-replica-tiers}
code=$?
bins=$LOGS/bins-$ROUND; rm -rf $bins; mkdir -p $bins; : > $bins/list.tsv
python3 -I -c 'import json,sys,os,shutil
bins=sys.argv[2]
for n,line in enumerate(open(sys.argv[1],encoding="utf8",errors="replace")):
    if "\"compiler-artifact\"" not in line: continue
    row=json.loads(line[line.index("{"):])
    if row.get("executable") and row["profile"]["test"]:
        name=row["target"]["name"]
        target=f"{bins}/{n}-{name}"; shutil.copy2(row["executable"],target)
        open(f"{bins}/list.tsv","a",encoding="utf8").write(os.path.dirname(row["manifest_path"])+"\t"+name+"\t"+target+"\n")' $LOGS/round-$ROUND.log $bins
echo "compile $code, binaries $(wc -l < $bins/list.tsv | tr -d ' ')"
echo "stage tree at end $(cd $S/tree && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 shasum -a 256 | shasum -a 256 | cut -c1-16) (start $sum)"
exit $code
