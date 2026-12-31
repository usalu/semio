#!/usr/bin/env python3
"""🔁️ Kept record against a fresh call on a real program: clones (APFS, no copies of the data) the files one configuration of a live measurement loads into a scratch folder, gives it its own package links, then judges: fresh, kept unchanged, the most imported file changed in its body only (kept, fresh), one of its exports renamed (kept, fresh). usage: types-kept-change.py <scratch folder of types-kept-live.sh> <project>"""
import collections,glob,importlib.util,json,os,re,shutil,subprocess,sys
HERE=os.path.dirname(os.path.abspath(__file__));R=os.path.realpath(os.path.expanduser("~/Documents/semio"));S=os.path.realpath(sys.argv[1]);P=sys.argv[2];C=S+"/copy";K=S+"/changed"
TSC=R+"/node_modules/@typescript/typescript-darwin-arm64/lib/tsc";config=json.load(open(f"{S}/live/{P}.json"))
listed=subprocess.run([TSC,"-p",f"{S}/live/{P}.json","--listFilesOnly","--incremental","false"],cwd=R,capture_output=True,text=True).stdout.split("\n")
inside=sorted({os.path.relpath(os.path.realpath(f),R) for f in listed if os.path.isabs(f) and os.path.isfile(f) and os.path.realpath(f).startswith(R+"/") and "/node_modules/" not in f})
def clone(rel):
    to=C+"/"+rel
    if os.path.exists(to) or not os.path.isfile(R+"/"+rel):return
    os.makedirs(os.path.dirname(to),exist_ok=True);subprocess.run(["/bin/cp","-c",R+"/"+rel,to],check=True)
for rel in inside:
    clone(rel);d=os.path.dirname(rel)
    while True:
        clone(os.path.join(d,"package.json"));clone(os.path.join(d,"tsconfig.json"))
        if not d:break
        d=os.path.dirname(d)
extends=os.path.relpath(config["extends"],R)
while extends:
    clone(extends);held=json.load(open(R+"/"+extends)).get("extends");extends=held and os.path.normpath(os.path.join(os.path.dirname(extends),held))
if not os.path.lexists(C+"/node_modules"):os.symlink(R+"/node_modules",C+"/node_modules")
s=importlib.util.spec_from_file_location("own",HERE+"/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/own-packages.py");own=importlib.util.module_from_spec(s);s.loader.exec_module(own)
print(json.dumps({"program files of the checkout":len(inside),"own package links":own.own(C,R)}),flush=True)
os.makedirs(K,exist_ok=True)
def configured(name,record):
    held=json.loads(json.dumps(config).replace(R+"/",C+"/"));held["compilerOptions"]["tsBuildInfoFile"]=record;path=f"{K}/{name}.json";json.dump(held,open(path,"w"),ensure_ascii=False,indent=1);return path
def call(label,record):
    path=configured(label,record);subprocess.run([sys.executable,"-I",HERE+"/types-kept-call.py",C,path,label],check=True)
    return open(path+"."+label+".rows").read()
kept=K+"/kept.tsbuildinfo"
def both(step):
    a=call(step+"-kept",kept);b=call(step+"-fresh",f"{K}/{step}.tsbuildinfo");print(json.dumps({"step":step,"kept equals fresh":a==b,"rows":len(b.strip().split("\n"))}),flush=True);return b
first=call("first",kept);live=open(f"{S}/live/{P}.json.fresh.rows").read();print(json.dumps({"copy equals live":first==live}),flush=True)
call("nothing-kept",kept)
count=collections.Counter()
for rel in inside:
    for spec in re.findall(r'from\s*["\'](\.{1,2}/[^"\'\n]+)["\']',open(C+"/"+rel,errors="replace").read()):
        to=os.path.normpath(os.path.join(os.path.dirname(rel),spec))
        if os.path.isfile(C+"/"+to):count[to]+=1
wide,importers=next((f,n) for f,n in count.most_common() if re.search(r"^export (?:async )?function (\w+)",open(C+"/"+f).read(),re.M));text=open(C+"/"+wide).read()
print(json.dumps({"widely imported":wide,"direct importers in the program":importers},ensure_ascii=False),flush=True)
open(C+"/"+wide,"w").write(text+"\n// later\n");both("body")
name=re.search(r"^export (?:async )?function (\w+)",text,re.M)[1];open(C+"/"+wide,"w").write(re.sub(r"^(export (?:async )?function )"+name+r"\b",r"\g<1>"+name+"Renamed",text,count=1,flags=re.M));both("export")
