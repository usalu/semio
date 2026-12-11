import os,re,sys
root='/Users/ueli/Documents/semio/🧰️framework'
modre=re.compile(r'^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+([a-z_0-9]+)\s*;')
pathre=re.compile(r'#\[path\s*=\s*"([^"]+)"\]')
out=[]
for d,dirs,files in os.walk(root):
    dirs[:]=[x for x in dirs if x not in('target','node_modules','.cache','.git')]
    for f in files:
        if not f.endswith('.rs'): continue
        p=os.path.join(d,f)
        try: lines=open(p,encoding='utf8').read().split('\n')
        except: continue
        attrs=[]
        for l in lines:
            s=l.strip()
            if s.startswith('#['): attrs.append(s); continue
            m=modre.match(l)
            if m:
                name=m.group(1); path=None
                for a in attrs:
                    pm=pathre.search(a)
                    if pm: path=pm.group(1)
                if path: ok=os.path.exists(os.path.normpath(os.path.join(d,path)))
                else:
                    base=os.path.splitext(f)[0]
                    cands=[os.path.join(d,name+'.rs'),os.path.join(d,name,'mod.rs')]
                    if f not in('lib.rs','main.rs','mod.rs'): cands+=[os.path.join(d,base,name+'.rs'),os.path.join(d,base,name,'mod.rs')]
                    ok=any(os.path.exists(c) for c in cands)
                if not ok: out.append((p[len(root):],name,path))
            if s and not s.startswith('//') : attrs=[]
for o in out: print(*o,sep=' | ')
print(len(out),'missing')
