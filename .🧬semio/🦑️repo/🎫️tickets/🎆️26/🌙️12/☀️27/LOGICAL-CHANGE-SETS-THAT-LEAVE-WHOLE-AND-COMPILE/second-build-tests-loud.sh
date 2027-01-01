#!/bin/zsh
# usage: zsh second-build-tests.sh <check folder> <package folder below 🔁️replica> <test program> [options of test-program-trial.py]
# Gives the test program its own temporary folder (built in: <build folder>/tmp) as the only place it may write, inside the proven fence. The folder is emptied before each run.
set -u; T=${0:A:h} F=${1:A} K=$2 P=${3:A}; shift 3; B=$HOME/.local/share/semio/second-build-target/b
python3 -I -c 'import os,shutil,sys
p=sys.argv[1];assert p.endswith("/.local/share/semio/second-build-target/b/tmp")
shutil.rmtree(p,ignore_errors=True)' $B/tmp
cd /Users/ueli/Documents/semio || exit 2
exec repo capacity run --memory=2048 --cpu=4 -- env TRIAL=test-program-trial-loud.py zsh $T/base-trial.sh $P $B/tmp "--cwd=$F/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/$K/📦️packages/🦀️rust" "$@"
