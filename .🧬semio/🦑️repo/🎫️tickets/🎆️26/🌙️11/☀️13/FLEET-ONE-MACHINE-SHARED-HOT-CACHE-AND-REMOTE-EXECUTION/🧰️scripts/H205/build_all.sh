#!/bin/zsh
# H205: rebuilds the whole stage from the live tree (cwd = this folder). usage: build_all.sh
SPD=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
S2=$SPD/H203/s2/tree
rm -rf $SPD/H205/stage
python3 -I fixrows.py route || exit 1
EXTRA=$S2 python3 -I fixrows.py rows || exit 1
EXTRA=$S2 python3 -I fixrows.py targets || exit 1
python3 -I term.py || exit 1
python3 -I land_edit.py || exit 1
python3 -I member.py || exit 1
python3 -I member_test.py || exit 1
python3 -I - <<'PY'
import json,hashlib,os
d=json.load(open("/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H205/stage/stage.json"))
for p,h in d["bases"].items():
    f="/Users/ueli/Documents/semio/"+p
    live=hashlib.sha256(open(f,"rb").read()).hexdigest() if os.path.exists(f) else None
    if live!=h:print("STALE",p)
print(len(d["bases"]),"files")
PY
