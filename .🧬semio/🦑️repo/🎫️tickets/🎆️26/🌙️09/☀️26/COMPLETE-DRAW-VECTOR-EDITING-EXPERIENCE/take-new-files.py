"""📥️ Fetches the files of the given folders that a peer has and this tree lacks; never overwrites. Usage: <ticket folder, absolute> <origin> <folder>…"""
import sys,os,base64
T,h,*dirs=sys.argv[1:]; src=open(os.path.join(T,"fetch-missing.py"),encoding="utf8").read().split("members=re.findall")[0]; ns={}; exec(src,ns)
files=[]; todo=list(dirs)
while todo:
    r=ns["call"](h,"listing",{"dirs":todo[:40]}); todo=todo[40:]
    for row in r["rows"]:
        for e in row.get("entries") or []:
            if e[0] in ("node_modules","target","🗑️generated"): continue
            (todo if e[1]=="d" else files).append(row["dir"]+"/"+e[0])
new=[f for f in files if not os.path.exists(f)]; print(h,"files",len(files),"absent here",len(new),flush=True); n=0
for i in range(0,len(new),8):
    for x in ns["call"](h,"read",{"paths":new[i:i+8]})["rows"]:
        if "base64" in x and not os.path.exists(x["path"]): os.makedirs(os.path.dirname(x["path"]),exist_ok=True); open(x["path"],"wb").write(base64.b64decode(x["base64"])); n+=1; print("  ",x["path"][-90:],flush=True)
print("took",n)
