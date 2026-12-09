import json,glob,hashlib,os,sys
root=os.getcwd()
for d in sorted(glob.glob(".🧬semio/🦑️repo/⚡️cache/implementation/*/")):
    try:c=json.load(open(d+"current.json"))
    except Exception:continue
    f=d+c["digest"]+".seal.json"
    r=json.load(open(f));t=r.get("tree")
    if not t:continue
    n=0
    for row in t["files"]:
        try:h=hashlib.sha256(open(os.path.join(root,row[0]),"rb").read()).hexdigest()
        except Exception:continue
        if h!=row[1] and row[2]!="stale":row[2]="stale";n+=1
    if n:
        tmp=f+".heal";json.dump(r,open(tmp,"w"),ensure_ascii=False,separators=(",",":"));os.replace(tmp,f)
    print(c["entry"].split("🏗️build/")[1][:36],"stale files marked:",n)
