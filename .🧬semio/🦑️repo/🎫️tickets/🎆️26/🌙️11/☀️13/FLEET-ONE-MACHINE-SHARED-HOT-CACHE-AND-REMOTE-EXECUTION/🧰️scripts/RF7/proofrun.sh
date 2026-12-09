#!/bin/zsh
# 🧪 usage: proofrun.sh typecheck|test PROOFSTAGE OUTFILE STAGE... : runs the .ts files (typecheck) or the test .ts files (test) of STAGE... against the proof stage
T=${0:A:h:h:h}
cd /Users/ueli/Documents/semio
mode=$1; ps=$2; out=$3; shift 3
files=("${(@f)$(python3 $T/🧰️scripts/RF7/stagefiles.py $@ | sort)}")
[ $mode = test ] && files=(${(M)files:#*🧪️tests/*})
$T/🧰️scripts/proof-slot.sh RF7 repo stage $mode $ps --lang=en -- $files > $out 2>&1
echo "rc=$? files=${#files}" >> $out
