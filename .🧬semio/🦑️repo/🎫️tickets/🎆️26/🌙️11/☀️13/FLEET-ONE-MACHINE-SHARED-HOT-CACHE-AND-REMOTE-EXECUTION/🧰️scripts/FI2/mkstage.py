import hashlib,json,os,shutil
L="/Users/ueli/Documents/semio";R="/Users/ueli/semio-wave-sp/1205/FI2";W=R+"/work"
deletes=[l for l in open(W+"/deletes.txt",encoding="utf8").read().split("\n") if l]
files=[]
for d,_,fs in os.walk(W+"/tree"):
    for f in fs:files.append(os.path.relpath(os.path.join(d,f),W+"/tree"))
def part_of(r):
    if "🚉️land" in r or "🛬️landing" in r or "🧊️frozen-run" in r or r.endswith("build-guide.md"):return "c"
    if "🏃️execute" in r or "⌨️command/🧪️tests" in r or "⏱️profile/📊️cpu/🧪️tests" in r or "🚪️command/🧪️tests" in r or "🔁️dependencies/🧪️tests" in r:return "b"
    return "a"
STACK=["/Users/ueli/semio-wave-sp/1205/AW1/b","/Users/ueli/semio-wave-sp/1205/AW1/a","/Users/ueli/semio-wave-sp/1204/SI1/stage","/Users/ueli/semio-wave-sp/1205/FI1/a"]
titles={"b":"Migrate the command tests onto the sealed execution file and delete the dead captured-command executor","a":"Sealed is the only implementation mode: live is refused, every command, task, owner and child runs the generation its command started with, drift is information only, an unpromotable store or an unstartable snapshot ends exit 75 and withdraws the pointer; the door tests drive the door main directly",
"c":"Every repo land (single, batch, rollback) promotes the generation it landed through the live front door in promote mode (blocked is information only); frozen-run laws: a peer edit during a run never reaches the running command"}
for part in "abc":
    S=R+"/"+part;shutil.rmtree(S+"/tree",ignore_errors=True);shutil.rmtree(S+"/base",ignore_errors=True);os.makedirs(S+"/base")
    sel=[f for f in files if part_of(f)==part];dl=[d for d in deletes if part_of(d)==part]
    bases={}
    def base(rel):
        p=os.path.join(L,rel)
        for st in STACK:
            if os.path.exists(st+"/tree/"+rel):p=st+"/tree/"+rel;break
        if not os.path.exists(p):return None
        b=open(p,"rb").read();h=hashlib.sha256(b).hexdigest();open(S+"/base/"+h,"wb").write(b);return h
    for rel in sel:
        os.makedirs(os.path.dirname(os.path.join(S,"tree",rel)),exist_ok=True);shutil.copyfile(W+"/tree/"+rel,S+"/tree/"+rel);bases[rel]=base(rel)
    for rel in dl:bases[rel]=base(rel)
    json.dump({"version":1,"id":"FI2"+part,"lane":"FI2","title":titles[part],"bases":dict(sorted(bases.items())),"deletes":dl},open(S+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
    print(part,len(bases))
