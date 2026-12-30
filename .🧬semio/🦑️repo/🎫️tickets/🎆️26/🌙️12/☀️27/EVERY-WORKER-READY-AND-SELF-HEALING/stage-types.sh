#!/bin/zsh
export SEMIO_REPO_CHANGES=off
export SEMIO_LAND_RUST_REMOTE=never
export SEMIO_LAND_REMOTE=never
# Type check of one stage with its own .ts files named, so that it also checks after a landing. The log must show a file count above zero. Usage: stage-types.sh <stage>
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
F=("${(@f)$(python3 -I -c "
import json,os,sys
print('\n'.join(p for p in json.load(open(os.path.expanduser('~/.local/share/semio/'+sys.argv[1]+'/stage.json')))['bases'] if p.endswith(('.ts','.tsx'))))" $1)}")
print "named files ${#F}"; timeout --signal=TERM 2580 python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "$1" nice -n 15 repo stage typecheck "$HOME/.local/share/semio/$1" --language en -- $F; a=$?
echo "$1 types exit $a"; exit $a
