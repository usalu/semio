#!/bin/zsh
# usage: zsh second-build-libraries.sh <crate>... : builds and runs the library tests of these crates from the work folder, each inside the fence.
set -u; T=${0:A:h}; cd $T; W=$HOME/.local/share/semio/second-build-work-folder; A=(); for c in $@; do A+=(-p $c); done; date "+%T"
zsh check-second-build-here.sh $W test --no-run --lib --locked --offline --message-format short $A > 🗑️generated/build-libraries.txt 2>&1; R=$?
grep -E "(^|: )error" 🗑️generated/build-libraries.txt | sort -u | cut -c1-600 | head -20; (( R == 0 )) || { echo "BUILD FAILED $R"; exit 1; }
grep -E "^ +Executable" 🗑️generated/build-libraries.txt | while read -r _ rest; do P=$(print -r -- "$rest" | grep -oE "/Users/[^)]*"); N=${P:t}; C=$(print -r -- $P | sed -E 's|.*/build/([^/]+)/.*|\1|')
K=$(grep -rl --include=Cargo.toml "^name = \"$C\"" "$W/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree" | head -1); K=${K#*🤝️shared-worktree/}; K=${K%/📦️packages/*}
echo "== $C"; zsh second-build-tests.sh $W "$K" $P --threads=4 > 🗑️generated/run-$C.txt 2>&1; grep -E "^WHOLE|panicked|NOT PROVEN|^assertion|^ +(left|right):" 🗑️generated/run-$C.txt | cut -c1-320; done; date "+%T"
