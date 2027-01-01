#!/bin/zsh
# usage: zsh second-build-round.sh <number> <test name,...> [--whole]
# One round: joins the stages as check-<number>, builds the scenarios in the work folder, runs the named tests inside the fence, with --whole the whole suite after them.
set -u; T=${0:A:h}; cd $T; N=$1 F=$2; W=$HOME/.local/share/semio/second-build-work-folder; date "+%T"
python3 -I join-second-build.py $N > 🗑️generated/join-$N.txt 2>&1; J=$?; grep -v "^joined  " 🗑️generated/join-$N.txt; (( J == 0 )) || { echo "NOT JOINED, nothing built"; exit 1; }
E="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🧪️tests/🐍️.py"; cp "/Users/ueli/Documents/semio/$E" "$W/$E"
zsh check-second-build-here.sh $W test --no-run --locked --offline --message-format short -p semio-framework-replica-engine --test scenarios > 🗑️generated/build-$N.txt 2>&1; R=$?
grep -E "(^|: )error" 🗑️generated/build-$N.txt | sort -u | cut -c1-600 | head -20; (( R == 0 )) || { echo "BUILD FAILED $R"; exit 1; }
P=$(grep -oE "/Users/[^)]*scenarios-[0-9a-f]+" 🗑️generated/build-$N.txt | head -1); ONLY=(--only-first); [[ ${3:-} == --whole ]] && ONLY=()
zsh second-build-tests.sh $W "🔁️replica/⚙️engine" $P --threads=4 $ONLY --first=$F > 🗑️generated/run-$N.txt 2>&1
grep -vE "^Run|^\[cap|refused:|^First" 🗑️generated/run-$N.txt | cut -c1-900; date "+%T"
