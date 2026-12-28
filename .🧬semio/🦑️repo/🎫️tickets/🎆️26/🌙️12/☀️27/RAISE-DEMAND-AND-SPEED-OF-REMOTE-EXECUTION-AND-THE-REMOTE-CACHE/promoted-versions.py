"""🏛️ Lists per promoted command whether the version in force holds the given files as they are live. Read only. Usage, from the checkout root: python3 -I promoted-versions.py <repo path of a file>…"""
import hashlib,json,os,re,sys,time
root=".🧬semio/🦑️repo/⚡️cache/implementation/";live={p:hashlib.sha256(open(p,"rb").read()).hexdigest() for p in sys.argv[1:]};behind=0
print(time.strftime("%H:%M:%S"))
for name in sorted(os.listdir(root)):
    folder=root+name;current=folder+"/current.json"
    if not re.fullmatch("[0-9a-f]{16}",name) or not os.path.exists(current):continue
    row=json.load(open(current));manifest=folder+"/"+row["digest"]+".json";entry=row["entry"].split("🏗️build/")[-1]
    if not os.path.exists(manifest):print("??",entry,"manifest missing");continue
    files={r["path"]:r["sha256"] for r in json.load(open(manifest))["files"]};held=[p for p in live if p in files];old=[p for p in held if files[p]!=live[p]];behind+=bool(old)
    print("--" if not held else "OLD" if old else "ok ",entry,time.strftime("%H:%M:%S",time.localtime(os.path.getmtime(current))),"holds",len(held),"behind",[p.split("/")[-2]+"/"+p.split("/")[-1] for p in old])
print("behind:",behind)
