#!/bin/sh
# usage: fresh-six.sh; brings the hub's copies of the machines that only receive up to date: what was written since the last copy, in the folders known there. Three machines at a time; reads the machines only.
cd "$HOME/.local/share/semio" || exit 1; export SEMIO_REPO_SELF_REINSTALL=off
one() { m=$1; min=$(python3 -I -c "import os,time;print(int((time.time()-os.path.getmtime('$m-unsent.sqlite'))/60)+20)"); nice python3 -B -I young-copy.py $m $min; }
( one m22; one m06 ) & ( one m20; one m17 ) & ( one m02; one m11 ) & wait; echo done
