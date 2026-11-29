"""H212: restages H191/stage-1 on live into SP/H212/stage-1 (declaration policy from apply-policy.py output in W/generated/H212/stage1-policy.json, schema three-way). usage: restage1.py"""
import hashlib,json,os,re,shutil,subprocess
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad"
R="/Users/ueli/Documents/semio"
T=R+"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/"
S=SP+"/H212/stage-1"
if os.path.exists(S): shutil.rmtree(S)
shutil.copytree(SP+"/H191/stage-1",S)
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest()
shutil.copy(T+"/wave-1127/🗑️generated/H212/stage1-policy.json",S+"/tree/"+L+"🔣️.json")
f="🧬️schema/🔣️.json"
t=open(R+"/"+L+f,encoding="utf8").read()
base=re.sub(r',\n            "foreignProjects": \{.*?\n            \}\n(?=          \})',"\n",t,flags=re.S)
d=json.load(open(S+"/stage.json",encoding="utf8"))
print("base ok",hashlib.sha256(base.encode()).hexdigest()==d["bases"][L+f])
bp=SP+"/H212/m/base-s1-schema"; open(bp,"w",encoding="utf8").write(base)
print("merge rc",subprocess.run(["git","merge-file",S+"/tree/"+L+f,bp,R+"/"+L+f]).returncode)
for p in d["bases"]:
    if d["bases"][p] is not None and os.path.exists(R+"/"+p): d["bases"][p]=sha(R+"/"+p)
json.dump(d,open(S+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=2)
