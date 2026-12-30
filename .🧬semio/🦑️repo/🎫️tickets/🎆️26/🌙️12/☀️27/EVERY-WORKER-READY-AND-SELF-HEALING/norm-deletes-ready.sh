#!/bin/sh
# 🗑️ NOT RUN. Waits for the user's yes to exactly these 151 deletions on all machines (norm of g1-m08, landed 29 December 2026).
# Announces them, so that the hub sends them while its deletion brake stays closed for everything else. `YES-151` beside this file must exist (the main session makes it when the user has said yes).
cd "$(dirname "$0")" || exit 1
[ -e YES-151 ] || { echo "no yes yet: nothing done"; exit 2; }
export SEMIO_REPO_SELF_REINSTALL=off
python3 -I - <<'P' || exit 3
import json,os,sys
R='/Users/ueli/Documents/semio/';d=json.load(open(os.path.expanduser('~/.local/share/semio/m08-norm-CHECK-stage/stage.json')))['deletes']
a=sum(p.startswith('✏️s/🔌️plugins/📕️norm/') for p in d);b=sum(p.startswith('🌎️hub/🧩️compositions/📕️norm/') for p in d);back=[p for p in d if os.path.lexists(R+p)]
print('listed',len(d),a,b,'back on live',len(back));sys.exit(0 if (len(d),a,b,len(back))==(151,114,37,0) else 1)
P
cd /Users/ueli/Documents/semio || exit 1
repo replica intend --prefix="✏️s/🔌️plugins/📕️norm" --max=114 --minutes=120 --reason="norm of g1-m08, landed 29 December: 114 files it deleted" --language=en &&
repo replica intend --prefix="🌎️hub/🧩️compositions/📕️norm" --max=37 --minutes=120 --reason="norm of g1-m08, landed 29 December: 37 files it deleted" --language=en
