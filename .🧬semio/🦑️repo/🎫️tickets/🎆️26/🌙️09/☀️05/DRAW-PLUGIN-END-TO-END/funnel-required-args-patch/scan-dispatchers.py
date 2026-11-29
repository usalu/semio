import re,os,sys,json
root=sys.argv[1]
decl=re.compile(r'(?:bounded_catalog|ActionDefinition::new|CommandDefinition::new|ActionDefinition::[a-z_]+|CommandDefinition::[a-z_]+)\(\s*"([A-Za-z0-9_]+)"')
arg=re.compile(r'ActionArgDef::[a-z_]+\(\s*"([A-Za-z0-9_]+)"')
sites=re.compile(r'(?:_action|\.action|dispatch_action|action_args|command_args)\(\s*"([A-Za-z0-9_]+)"\s*,\s*(None|Some\()')
keys=re.compile(r'\(\s*"([A-Za-z0-9_]+)"\s*,')
required={}
files=[]
for d,_,fs in os.walk(root):
    if "/.cache" in d or "node_modules" in d or "/🧪️" in d: continue
    for f in fs:
        if f.endswith(".rs"): files.append(os.path.join(d,f))
for p in files:
    s=open(p,errors="ignore").read()
    ms=list(decl.finditer(s))
    for i,m in enumerate(ms):
        end=ms[i+1].start() if i+1<len(ms) else len(s)
        block=s[m.end():min(end,m.end()+6000)]
        req=[]
        for a in arg.finditer(block):
            tail=block[a.end():a.end()+700]
            stop=re.search(r'ActionArgDef::',tail)
            seg=tail[:stop.start()] if stop else tail
            if ".required()" in seg: req.append(a.group(1))
        if req: required.setdefault(m.group(1),{"required":set(),"file":p})["required"].update(req)
out=[]
for p in files:
    s=open(p,errors="ignore").read()
    for m in sites.finditer(s):
        aid=m.group(1)
        if aid not in required: continue
        seg=s[m.end():m.end()+500] if m.group(2).startswith("Some") else ""
        given=set(keys.findall(seg.split(";")[0][:400]))
        miss=sorted(required[aid]["required"]-given)
        if m.group(2)=="None" or miss:
            out.append({"action":aid,"required":sorted(required[aid]["required"]),"site":p,"line":s[:m.start()].count("\n")+1,"missing":miss if m.group(2)!="None" else sorted(required[aid]["required"])})
print(json.dumps(out,ensure_ascii=False,indent=1))
