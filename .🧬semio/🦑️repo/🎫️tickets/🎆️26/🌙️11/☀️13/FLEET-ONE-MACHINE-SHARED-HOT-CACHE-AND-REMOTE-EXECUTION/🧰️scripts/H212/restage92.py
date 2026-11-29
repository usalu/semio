"""H212: restages H199/stage-H92 on live and SP/H205/stage into SP/H212/stage-H92 (hand-resolved land merges are read from SP/H212/m). usage (after the m/ merges exist): restage92.py"""
import hashlib,json,os,re,subprocess
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad"
R="/Users/ueli/Documents/semio"
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
S=SP+"/H212/stage-H92"
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest()
land={"🚉️land/🔣️.json":"🔣️.json.res","🚉️land/🧬️schema/🔣️.json":"🧬️schema/🔣️.json.res","🚉️land/🔬️gates/🟦️.ts":"🔬️gates/🟦️.ts.res","🚉️land/📖️texts/🔣️.json":"📖️texts/🔣️.json.out","🚉️land/🧪️tests/🟦️.ts":"🧪️tests/🟦️.ts.out"}
for f,m in land.items():
    open(S+"/tree/"+L+f,"wb").write(open(SP+"/H212/m/"+m,"rb").read())
def merge(f):
    live=R+"/"+L+f; cur=S+"/tree/"+L+f
    t=open(live,encoding="utf8").read()
    base=t.replace('    "declaration": "vitestConfigs",\n    "foreignProjects": ["✏️s/🧑‍💻dev/📐️cad/📦️packages/🟦️typescript"]\n','    "declaration": "vitestConfigs"\n')
    base=re.sub(r',\n            "foreignProjects": \{.*?\n            \}\n(?=          \})',"\n",base,flags=re.S) if f.endswith("schema/🔣️.json") else base
    return base
d=json.load(open(S+"/stage.json",encoding="utf8"))
d["id"]="h92-affected"; d["after"]=["stage"]
for f in ["🔬️test-file/🔣️.json","🔬️test-file/🧬️schema/🔣️.json"]:
    base=merge(f); old=d["bases"][L+f]
    bp=SP+"/H212/m/base-"+f.replace("/","_"); open(bp,"w",encoding="utf8").write(base)
    print(f,"reconstructed base matches recorded:",hashlib.sha256(base.encode()).hexdigest()==old)
    cur=S+"/tree/"+L+f; rc=subprocess.run(["git","merge-file",cur,bp,R+"/"+L+f]).returncode
    print(" merge rc",rc)
for p in list(d["bases"]):
    if d["bases"][p] is None: continue
    if p.startswith(L+"🚉️land/") and p[len(L):] in land:
        d["bases"][p]=sha(SP+"/H205/stage/tree/"+p)
    else: d["bases"][p]=sha(R+"/"+p)
json.dump(d,open(S+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=2)
