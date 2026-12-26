import os,re,sys,tomllib,json
exec(open('scan.py',encoding='utf-8').read().split('for n,d,t in sorted(crates):')[0].replace("if 'raster' in n or 'plugin-app-impl' in n or 'plugin_app_impl' in n: crates.append((n,d,t))","crates.append((n,d,t))"))
T='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END'
changed=set()
for n in ('image-limits-on-l2-2026-12-24','long-operation-rebase','law-bare-identity-reexport-on-l2'):
    for l in open(f'{T}/{n}.patch',encoding='utf-8'):
        if l.startswith('+++ '):
            p=l[4:].split('\t')[0].strip().split('/',1)[1]
            if p.endswith('.rs'): changed.add(os.path.normpath(os.path.join(root,p)))
out={}; covered=set()
for n,d,t in crates:
    if not t.get('package'): continue
    files=set(); tests.clear()
    try: walk(os.path.join(d,t.get('lib',{}).get('path','src/lib.rs')),False,files)
    except Exception: continue
    hit=files&changed
    if hit: out[n]=os.path.relpath(os.path.join(d,'Cargo.toml'),root); covered|=hit
    seen_files.clear()
print(len(changed),'changed rs; crates',len(out),'uncovered',[os.path.relpath(f,root)[-90:] for f in changed-covered])
json.dump(out,open('owners.json','w'),ensure_ascii=False)
for n in out: print(' ',n)
