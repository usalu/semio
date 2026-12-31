#!/bin/zsh
# 🧾️ joint-check.sh <number>: the official type check of joint-types-<number>-CHECK-ONLY-stage in the slot for finished pool copies, the own errors of each stage, and then live's own text of every file with errors through the same compiler, so that `old` is proven. Exit 0 only when every error is live's own.
[ -n "$ZSH_VERSION" ] || exec /bin/zsh "$0" "$@"
O=${0:A:h}; G=$O/🗑️generated; H=$HOME/.local/share/semio; n=$1; j=joint-types-$n-CHECK-ONLY-stage; l=joint-$n-live-CHECK-ONLY-stage; cd /Users/ueli/Documents/semio || exit 9
[ -f $H/$j/stage.json ] || { echo "no $j"; exit 9; }
export SEMIO_REPO_CHANGES=off SEMIO_LAND_REMOTE=never NO_COLOR=1; slot=("$O"/../../☀️17/SATURATE*/hub-slot.py)
run() { python3 -I "$slot[1]" fast-landings sh "$O/typecheck-in-finished-pool.sh" "$H/$1" > "$2" 2>&1; local r=$?; echo "$1: $(grep -aE 'typecheck: (FAILED|ok)' "$2" | head -1 | cut -c1-170) | exit $r | $(date +%T)"; return $r; }
run $j $G/types-joint-$n.log && { echo "clean"; exit 0; }
grep -aqE 'typecheck: (FAILED|ok)' $G/types-joint-$n.log || { echo "NO VERDICT"; tail -3 $G/types-joint-$n.log | cut -c1-250; exit 8; }
python3 -I $O/joint-errors.py $G/types-joint-$n.log $G/joint-types-$n-sums.json 2>&1 | grep -vE '^ +[0-9]+ known' | cut -c1-240
known=($G/types-live.log $G/types-joint-*-live*.log(N)); known=(${known:#$G/types-joint-$n-live.log})
python3 -I $O/importers-live.py lay $G/types-joint-$n.log $j $l $known; [ "$(python3 -I -c 'import json,sys;print(len(json.load(open(sys.argv[1]))["bases"]))' $H/$l/stage.json)" = 0 ] || { run $l $G/types-joint-$n-live.log; grep -aqE 'typecheck: (FAILED|ok)' $G/types-joint-$n-live.log || { echo "NO VERDICT for live's side"; exit 8; }; known+=($G/types-joint-$n-live.log); }
python3 -I $O/importers-live.py say $G/types-joint-$n.log $j $known | grep -vE '^old +imports' | cut -c1-230; exit $pipestatus[1]
