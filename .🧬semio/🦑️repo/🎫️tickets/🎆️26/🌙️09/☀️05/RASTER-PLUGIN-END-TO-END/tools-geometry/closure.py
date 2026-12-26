import tomllib,os,re,sys,json,collections
root='/private/tmp/l2n'
byname={}
for d,ds,fs in os.walk(root):
    ds[:]=[x for x in ds if x not in('target','node_modules','w','.cache') and not x.startswith('🗑')]
    if 'Cargo.toml' in fs:
        try: t=tomllib.load(open(os.path.join(d,'Cargo.toml'),'rb'))
        except Exception: continue
        n=t.get('package',{}).get('name')
        if n: byname.setdefault(n,(d,t))
def wsdeps(d):
    while d.startswith(root):
        p=os.path.join(d,'Cargo.toml')
        if os.path.exists(p):
            t=tomllib.load(open(p,'rb'))
            if 'workspace' in t: return t['workspace'].get('dependencies',{}),d
        d=os.path.dirname(d)
    return {},root
def deps(n):
    d,t=byname[n]
    ws,_=wsdeps(d)
    secs=[t.get('dependencies',{})]+[x.get('dependencies',{}) for k,x in t.get('target',{}).items() if 'not(target_arch' not in k]
    for s in secs:
        for k,v in s.items():
            if isinstance(v,dict) and v.get('optional'): pass
            if isinstance(v,dict) and v.get('workspace'): v=ws.get(k,v)
            yield v.get('package',k) if isinstance(v,dict) else k
roots=[n for n in byname if n in('semio-framework-surface-paint','semio-framework-surface-rs','semio-hub-raster-component','semio-framework-os-renderer-engine','semio-renderer-wgpu','semio-framework-os-node-graph-rs') or re.search(r'renderer.*(wgpu|engine)',n) or n.startswith('semio-hub-raster')]
seen=set(); q=list(roots)
while q:
    n=q.pop()
    if n in seen or n not in byname: continue
    seen.add(n); q+=list(deps(n))
print(len(roots),'roots',len(seen),'crates',file=sys.stderr)
for n in sorted(seen): print(os.path.relpath(os.path.join(byname[n][0],'Cargo.toml'),root))
