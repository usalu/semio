# -*- coding: utf-8 -*-
"""H156: canonical overlay of the Go side for a single-package check: every member directory of a module is one file of one package (the repo build concatenates them the same way). Flattens the REAL workspace and sandbox modules (no stubs), the live members of the mcp module overlaid by the staged ones, and the staged tests. usage: gocheck.py <stage-tree> <out>"""
import os,re,shutil,sys
ROOT="/Users/ueli/Documents/semio"
ST,OUT=sys.argv[1],sys.argv[2]
M="🧰️framework/🛍️products/🦑️repo/🔨️modules"
C=M+"/💻️client/🔌️mcp"
WS=M+"/🏠️workspace/📦️packages/🐹️go"
shutil.rmtree(OUT,ignore_errors=True)
def flatten(src,dst,skip=()):
    os.makedirs(dst); n=0
    for base,dirs,files in os.walk(src):
        dirs[:]=sorted(d for d in dirs if d not in skip and d not in ("🧪️tests","dist") and not os.path.exists(os.path.join(base,d,"go.mod")))
        if "🐹️.go" in files:
            shutil.copyfile(os.path.join(base,"🐹️.go"),os.path.join(dst,"src%02d.go"%n)); n+=1
    return n
print("workspace",flatten(ROOT+"/"+WS,OUT+"/ws"),"sandbox",flatten(ROOT+"/"+WS+"/🏖️sandbox",OUT+"/sb"))
shutil.copyfile(ROOT+"/"+WS+"/go.mod",OUT+"/ws/go.mod"); shutil.copyfile(ROOT+"/"+WS+"/🏖️sandbox/go.mod",OUT+"/sb/go.mod")
t=re.sub(r"replace \S+ => \./🏖️sandbox\n?","",open(OUT+"/ws/go.mod",encoding="utf8").read()); open(OUT+"/ws/go.mod","w",encoding="utf8").write(t)
mod=OUT+"/root/"+C; os.makedirs(mod)
members=[d for d in sorted(os.listdir(ROOT+"/"+C)) if os.path.isfile(ROOT+"/"+C+"/"+d+"/🐹️.go")]
n=0
for d in members:
    staged=ST+"/"+C+"/"+d+"/🐹️.go"; live=ROOT+"/"+C+"/"+d+"/🐹️.go"
    source=staged if os.path.exists(staged) else live
    if re.search(r'"github.com/usalu/semio/repo/(cli|providers|tickets|launcher)"',open(source,encoding="utf8").read()): print("left out (imports a module outside the overlay):",d); continue
    shutil.copyfile(source,mod+"/src%02d.go"%n); n+=1
for d in sorted(os.listdir(ST+"/"+C)):
    p=ST+"/"+C+"/"+d+"/🐹️.go"
    if os.path.isfile(p) and d not in members: shutil.copyfile(p,mod+"/src%02d.go"%n); n+=1
for d in sorted(os.listdir(ST+"/"+C+"/🧪️tests")) if os.path.isdir(ST+"/"+C+"/🧪️tests") else []:
    p=ST+"/"+C+"/🧪️tests/"+d+"/🐹️.go"
    if os.path.isfile(p): shutil.copyfile(p,mod+"/"+re.sub(r"[^a-z0-9]","_",d.encode("ascii","ignore").decode() or "t")+"%02d_test.go"%n); n+=1
gm=open(ROOT+"/"+C+"/go.mod",encoding="utf8").read()
gm=re.sub(r"replace (\S+/(?:workspace|sandbox)) => \S+\n?","",gm)
gm=re.sub(r"replace (\S+) => (\S+)",lambda m:"replace "+m.group(1)+" => "+os.path.normpath(ROOT+"/"+C+"/"+m.group(2)),gm)
open(mod+"/go.mod","w",encoding="utf8").write(gm)
shutil.copyfile(ROOT+"/go.work.sum",OUT+"/go.work.sum")
for d in sorted(os.listdir(ST+"/"+C+"/🧪️tests")) if os.path.isdir(ST+"/"+C+"/🧪️tests") else []:
    for name in os.listdir(ST+"/"+C+"/🧪️tests/"+d):
        if not name.endswith(".go"):
            os.makedirs(mod+"/🧪️tests/"+d,exist_ok=True); shutil.copyfile(ST+"/"+C+"/🧪️tests/"+d+"/"+name,mod+"/🧪️tests/"+d+"/"+name)
open(OUT+"/go.work","w",encoding="utf8").write("go 1.26.9\n\nuse (\n\t./root/"+C+"\n\t./ws\n\t./sb\n)\n")
for rel in ["🛰️daemon-client/🔣️.json","🧪️tests/🛰️daemon-client/🔣️.json"]:
    src=ST+"/"+M+"/🔌️mcp/"+rel
    if not os.path.exists(src): src="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H133/stage-mcp/tree/"+M+"/🔌️mcp/"+rel
    dst=OUT+"/root/"+M+"/🔌️mcp/"+rel; os.makedirs(os.path.dirname(dst),exist_ok=True); shutil.copyfile(src,dst)
print("mcp files",n)
