#!/bin/zsh
# usage: compare-programs.sh <old program> <new program> <result folder> <files> <kind fresh|old|before> <seconds> <runs> ; rounds-trial.py with both programs at the same time on the same made-up data, <runs> times, order of the starts in turns; then one table of all runs. Scratch folders only (base-trial.sh's sandbox); each run's data is removed after its log is kept.
T=${0:A:h}; OLD=${1:A} NEW=${2:A} OUT=$3; mkdir -p $OUT; export SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off TRIAL=rounds-trial.py; cd ${T%/.🧬semio/*}
for n in $(seq 1 $7); do
 one() { nice -n 19 repo capacity run --memory=1024 -- env TRIAL=rounds-trial.py zsh $T/base-trial.sh $1 $OUT/data-$2-$n --expect=$3 --files=$4 --kind=$5 --seconds=$6 > $OUT/$2-$4-$5-$n.log 2>&1 < /dev/null; rm -rf $OUT/data-$2-$n; }
 if (( n % 2 )); then one $OLD old today $4 $5 $6 & sleep 1; one $NEW new repaired $4 $5 $6 & else one $NEW new repaired $4 $5 $6 & sleep 1; one $OLD old today $4 $5 $6 & fi; wait
done
for w in old new; do for n in $(seq 1 $7); do echo "== $w run $n"; grep -A6 -E '^RESULT|^STOPPED' $OUT/$w-$4-$5-$n.log || tail -2 $OUT/$w-$4-$5-$n.log | cut -c1-200; done; done
