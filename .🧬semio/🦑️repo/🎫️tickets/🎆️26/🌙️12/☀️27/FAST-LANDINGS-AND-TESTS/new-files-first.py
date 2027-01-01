#!/usr/bin/env python3
"""🪜️ new-files-first.py <stage name>: lays the two landing folders of a stage whose changed files load new ones: `<name>-landing-1-stage` with every new file, `<name>-landing-2-stage` with every changed one. Names every changed file whose base is not live yet (a stage that follows another one). Stops when a new file is on live already, when the stage deletes files, or when a folder stands already."""
import subprocess,hashlib,json,os,shutil,sys
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");n=sys.argv[1].removesuffix("-stage");d=json.load(open(f"{S}{n}-stage/stage.json"))
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
if d.get("deletes"):sys.exit("deletes files: lay its steps by hand")
moved=[f for f,v in d["bases"].items() if sha(L+f)!=v]
if any(d["bases"][f] is None for f in moved):sys.exit("on live already: "+", ".join(f for f in moved if d["bases"][f] is None))
for f in moved:print("follows another stage:",f[-80:])
parts=[(i,{f:v for f,v in d["bases"].items() if (v is None)==(i==1)}) for i in(1,2)]
if not all(b for _,b in parts):sys.exit("needs no steps: all its files are new, or none is")
for i,b in parts:
    o=f"{S}{n}-landing-{i}-stage"
    if os.path.lexists(o):sys.exit("stands already: "+o)
for i,b in parts:
    o=f"{S}{n}-landing-{i}-stage"
    for f in b:os.makedirs(os.path.dirname(f"{o}/tree/{f}"),exist_ok=True);shutil.copy2(f"{S}{n}-stage/tree/{f}",f"{o}/tree/{f}")
    json.dump({**{k:v for k,v in d.items() if i==2 or not k.startswith("ownTexts")},"id":f"{n}-landing-{i}","title":f"{d['title']} (step {i} of 2)","bases":b},open(o+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);subprocess.run([sys.executable,"-I",os.path.dirname(os.path.abspath(__file__))+"/held.py","--hold",f"{n}-landing-{i}",f"Cut by new-files-first.py, {__import__('time').strftime('%d %b %H:%M')}: lands only by a GO."],check=True);print(i,len(b),"files",o.split("/")[-1])
