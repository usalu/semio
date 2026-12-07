#!/bin/zsh
# usage: RS78-install.sh <id> <stage-dir>; replaces the stage dir in place with the restaged copy unless a land with it is in flight
S=/Users/ueli/semio-wave-sp/1206/RS78
id=$1; dst=$2
LOG="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🗑️generated/H403/train.log"
[ -f "$S/$id/stage.json" ] || { echo missing; exit 1; }
python3 - "$LOG" "$dst" <<'PY' || exit 1
import re,sys
st={};en=set()
for l in open(sys.argv[1],errors="replace"):
    m=re.search(r" START (\S+?):? (.*)",l)
    if m:st[m.group(1)]=m.group(2)
    m=re.search(r" END (\S+?):? ",l)
    if m:en.add(m.group(1))
for k,v in st.items():
    if k not in en and sys.argv[2] in v:print("IN FLIGHT",k);sys.exit(1)
PY
rsync -a --delete "$S/$id/tree/" "$dst/tree/" && rsync -a --delete "$S/$id/base/" "$dst/base/" && cp "$S/$id/stage.json" "$dst/stage.json.tmp" && mv "$dst/stage.json.tmp" "$dst/stage.json" && echo installed $id
