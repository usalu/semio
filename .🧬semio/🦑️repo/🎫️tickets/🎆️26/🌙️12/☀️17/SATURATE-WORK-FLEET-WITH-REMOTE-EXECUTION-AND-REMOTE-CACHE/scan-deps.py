import os,re,sys,json
R="/Users/ueli/Documents/semio"
roots=sys.argv[1:] or [R+"/🧰️framework",R+"/✏️s",R+"/🌎️hub"]
IDENT=re.compile(r'(?<![A-Za-z0-9_:])(semio_[a-z0-9_]+|flow_extension_sdk|wit_bindgen)::')
PATH=re.compile(r'#\[\s*path\s*=\s*"([^"]+)"\s*\]')
def sources(entry,seen):
    entry=os.path.normpath(entry)
    if entry in seen or not os.path.isfile(entry):return
    seen.add(entry)
    try:t=open(entry,encoding='utf8',errors='ignore').read()
    except:return
    for m in PATH.finditer(t):
        sources(os.path.join(os.path.dirname(entry),m.group(1)),seen)
    # plain "mod x;" next to file
    d=os.path.dirname(entry)
    for m in re.finditer(r'^\s*(?:pub(?:\([a-z]+\))?\s+)?mod\s+([a-z0-9_]+)\s*;',t,re.M):
        prev=t[:m.start()][-200:]
        if '#[path' in prev.split('\n')[-2] if '\n' in prev else False:continue
        for c in (os.path.join(d,m.group(1)+'.rs'),os.path.join(d,m.group(1),'mod.rs')):
            if os.path.isfile(c) and c not in seen: sources(c,seen);break
def parse(path):
    sec="";doc={"package":None,"lib":{},"bin":[],"deps":set()}
    name=None;libp=None;bins=[]
    for line in open(path,encoding='utf8',errors='ignore'):
        l=line.strip()
        if not l or l.startswith('#'):continue
        m=re.match(r'^\[\[?([^\]]+)\]\]?$',l)
        if m:
            sec=m.group(1).strip()
            if sec=='bin':bins.append(None)
            m2=re.match(r'^(?:target\.[^.]+\.)?(?:dependencies|build-dependencies)\.(.+)$',sec)
            if m2:doc["deps"].add(m2.group(1).strip('"').replace('-','_'))
            continue
        kv=re.match(r'^([A-Za-z0-9_\-".]+)\s*=\s*(.*)$',l)
        if not kv:continue
        k,v=kv.group(1).strip('"').split('.')[0].strip('"'),kv.group(2)
        if sec=='package' and k=='name':name=v.strip().strip('"')
        elif sec=='lib' and k=='path':libp=v.strip().strip('"')
        elif sec=='bin' and k=='path':bins[-1]=v.strip().strip('"')
        elif re.match(r'^(?:target\..+\.)?(?:dependencies|build-dependencies)$',sec):
            doc["deps"].add(k.replace('-','_'))
            pm=re.search(r'package\s*=\s*"([^"]+)"',v)
            if pm:doc["deps"].add(pm.group(1).replace('-','_'))
    if name is None:return None
    return name,libp,[b for b in bins if b],doc["deps"]
def depnames(doc):
    out=set()
    for k in ('dependencies','build-dependencies'):
        for n,v in doc.get(k,{}).items(): out.add(n.replace('-','_')); 
        for n,v in doc.get(k,{}).items():
            if isinstance(v,dict) and 'package' in v: out.add(v['package'].replace('-','_'))
    for tgt in doc.get('target',{}).values():
        for k in ('dependencies','build-dependencies'):
            for n in tgt.get(k,{}): out.add(n.replace('-','_'))
    return out
gaps={}
for base in roots:
  for dp,dn,fn in os.walk(base):
    dn[:]=[d for d in dn if d not in('node_modules','.git','target','🗑️generated') and not d.startswith('.')]
    if 'Cargo.toml' not in fn:continue
    p=os.path.join(dp,'Cargo.toml')
    r=parse(p)
    if not r:continue
    nm,libp,bins,deps=r
    me=nm.replace('-','_')
    entries=[os.path.join(dp,libp or 'src/lib.rs')]+[os.path.join(dp,b) for b in bins]
    seen=set()
    for e in entries:sources(e,seen)
    for f in seen:
        if '🧪️' in f or '/tests/' in f or f.endswith('tests.rs'):continue
        try:t=open(f,encoding='utf8',errors='ignore').read()
        except:continue
        # drop test-gated: cut at first '#[cfg(test)]' module
        i=t.find('#[cfg(test)]')
        body=t if i<0 else t[:i]
        body=re.sub(r'//[^\n]*','',body); body=re.sub(r'"(?:[^"\\\n]|\\.)*"','""',body)
        for m in set(IDENT.findall(body)):
            if m==me or m in deps:continue
            if re.search(r'extern\s+crate\s+self\s+as\s+'+m+r'\b',body) or re.search(r'extern\s+crate\s+\w+\s+as\s+'+m+r'\b',body):continue
            gaps.setdefault(p,{}).setdefault(m,set()).add(os.path.relpath(f,R))
json.dump({p:{k:sorted(v)[:2] for k,v in g.items()} for p,g in gaps.items()},open('🗑️generated/scan-deps.json','w'),ensure_ascii=False,indent=1)
print(len(gaps),"packages with gaps")
for p,g in list(gaps.items())[:60]:print(os.path.relpath(p,R)[-90:],sorted(g))
