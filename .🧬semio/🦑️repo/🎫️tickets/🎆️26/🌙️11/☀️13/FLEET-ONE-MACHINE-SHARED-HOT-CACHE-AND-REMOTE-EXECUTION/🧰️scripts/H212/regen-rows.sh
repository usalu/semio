#!/bin/zsh
# usage (cwd = checkout): regen-rows.sh : regenerates the declaration rows of SP/H212/stage-1 against the live tree and the live policy (the other staged edits stay); prints the changed paths and refreshes the base hashes of the stage
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H212"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file"
cp "$B/🔣️.json" "$G/live-policy.json"
OVERRIDES="$T/🧰️scripts/H191/evidence/overrides2.json" python3 "$T/🧰️scripts/H191/gen-declarations.py" "$G/gen.json" "$G/live-policy.json" >> "$G/regen.log"
python3 "$T/🧰️scripts/H191/apply-policy.py" "$G/live-policy.json" "$G/gen.json" "$G/stage1-policy.new.json" >> "$G/regen.log"
python3 - "$SP/H212/stage-1" "$G/stage1-policy.new.json" <<'PY'
import difflib,hashlib,json,shutil,sys
S,new=sys.argv[1:3]
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🔣️.json"
cur=open(S+"/tree/"+B,encoding="utf8").read().splitlines();nw=open(new,encoding="utf8").read().splitlines()
for l in difflib.unified_diff(cur,nw,lineterm="",n=0):
    if l[:1] in "+-" and l[:3] not in ("+++","---"): print(l[:160])
shutil.copy(new,S+"/tree/"+B)
text=open(S+"/tree/"+B,encoding="utf8").read()
row='    {\n      "id": "bun-test-node-tickets",\n      "runner": "bun-test",\n      "environment": "node",\n      "paths": [\n      ".🧬semio/🦑️repo/🎫️tickets"\n      ]\n    },\n'
head='  "declarations": [\n'
assert text.count(head)==1
open(S+"/tree/"+B,"w",encoding="utf8").write(text.replace(head,head+row))
d=json.load(open(S+"/stage.json",encoding="utf8"))
d["bases"][B]=hashlib.sha256(open("/Users/ueli/Documents/semio/"+B,"rb").read()).hexdigest()
json.dump(d,open(S+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=2)
PY
