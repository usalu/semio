#!/bin/sh
# 🖼️ Union of the renderer mends over live as it is now, with the root lock Cargo makes over it, and its source folder whole-17-renderer-folder. Usage, from the checkout root: sh renderer-again.sh
D="$(dirname "$0")"; P=/private/tmp/claude-501/s/660433929186/scratchpad; rm -f "$P/lock-."; python3 -I "$P/ask.py" renderer-mends-2-stage . | cut -c1-600
python3 -I - "$P" <<'X' || exit 1
import json,os,shutil,sys,hashlib
H=os.path.expanduser("~/.local/share/semio/");U=H+"whole-17-renderer-union-CHECK-ONLY-stage";sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None;shutil.rmtree(U,ignore_errors=True);J={"version":1,"id":"whole-17-renderer-union-CHECK-ONLY","lane":"agent","title":"check only","after":[],"deletes":[],"bases":{}}
def put(p,f):os.makedirs(os.path.dirname(U+"/tree/"+p),exist_ok=True);shutil.copyfile(f,U+"/tree/"+p);J["bases"][p]=sha(p)
for s in("renderer-mends-2-stage","suppressed-owners-cautious-proposal-stage"):
    for p,b in json.load(open(H+s+"/stage.json"))["bases"].items():
        if sha(p)!=b and sha(p)!=sha(H+s+"/tree/"+p):sys.exit("moved: "+p)
        put(p,H+s+"/tree/"+p)
if os.path.exists(sys.argv[1]+"/lock-."):put("Cargo.lock",sys.argv[1]+"/lock-.")
json.dump(J,open(U+"/stage.json","w"),ensure_ascii=False);print(len(J["bases"]),"files in the union")
X
printf 'renderer\t.\tsemio-renderer-wgpu-frame-actions,semio-renderer-wgpu-shell-pointer\n' > "$D/whole-17.tsv"
FLAGS="--with=🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index,🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema" sh "$D/folders.sh" whole-17-renderer-union-CHECK-ONLY-stage whole-17 "$D/whole-17.tsv"
