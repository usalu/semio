import json,subprocess,re,os,sys
root='/Users/ueli/Documents/semio'
os.chdir(root)
files=subprocess.run(['git','ls-files','-co','--exclude-standard','*project.json'],capture_output=True,text=True).stdout.split('\n')
files=[f for f in files if f.endswith('project.json') and 'node_modules' not in f and '.🧬semio' not in f and os.path.exists(f)]
byname={}
for f in files:
    try: d=json.load(open(f,encoding='utf8'))
    except Exception: continue
    byname[d.get('name')]=(f,d)
OSDEV='@semio-tech/framework-os-dev'
osdev_script='🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts'
extra_osdev_deps=['@semio-tech/framework-plugin-web:support','semio-framework-os-infinite:fonts','@semio-tech/os-plugin-describe-rs:build','workspace:deps-wasm-opt','workspace:deps-browsers','@semio-tech/assets:build','semio-framework-canvas:stage-runtime-assets']
start=sys.argv[2:] or ['@semio-tech/semio-tech-play','@semio-tech/mit-bestand-demonstrator','@teaching/architecture-course']
seen=set(); scripts={}; unresolved=set(); missing_target=set(); inferred=set(); carets=set()
def pkgdeps(proj):
    f,d=byname[proj]
    out=set(d.get('implicitDependencies') or [])
    pj=os.path.join(os.path.dirname(f),'package.json')
    if os.path.exists(pj):
        try:
            p=json.load(open(pj,encoding='utf8'))
            for sec in ('dependencies','devDependencies'):
                for n in (p.get(sec) or {}):
                    if n in byname: out.add(n)
        except Exception: pass
    return out
def addscript(p,key):
    scripts.setdefault(p,set()).add(key)
def visit(proj,target):
    key=proj+':'+target
    if key in seen: return
    seen.add(key)
    if proj not in byname: unresolved.add(key); return
    f,d=byname[proj]
    t=d.get('targets',{}).get(target)
    if t is None:
        if proj==OSDEV:
            inferred.add(key); addscript(osdev_script,key)
            for e in extra_osdev_deps:
                p2,t2=e.rsplit(':',1); visit(p2,t2)
            m=re.match(r'(?:prepare|activate|serve|dev)-(.+)-react-(?:prototype|release)$',target)
            if m: visit('@semio-tech/plugin-registry','session-'+m.group(1))
        else: missing_target.add(key)
        return
    opts=t.get('options',{})
    cmd=opts.get('command')
    if cmd:
        m=re.search(r'bun\s+(?:--\S+\s+)*"?([^"\s]+\.(?:ts|mjs))"?',cmd)
        if m:
            cwd=opts.get('cwd') or os.path.dirname(f)
            p=os.path.normpath(os.path.join(cwd,m.group(1)))
            addscript(p,key)
    for dep in t.get('dependsOn',[]) or []:
        if isinstance(dep,dict):
            tg=dep.get('target')
            projs=dep.get('projects')
            if tg and isinstance(projs,str) and projs in byname: visit(projs,tg)
            elif tg and not projs and dep.get('dependencies'):
                carets.add(key+' ^'+tg)
                for p2 in pkgdeps(proj): visit(p2,tg)
            continue
        if dep.startswith('^'):
            carets.add(key+' '+dep)
            for p2 in pkgdeps(proj): visit(p2,dep[1:])
            continue
        if ':' in dep: p2,t2=dep.rsplit(':',1)
        else: p2,t2=proj,dep
        visit(p2,t2)
for s in ['@semio-tech/semio-tech-play','@semio-tech/mit-bestand-demonstrator','@teaching/architecture-course','@teaching/proctor']:
    if sys.argv[1:2] and sys.argv[1]!='all' and s!=sys.argv[1]: continue
    for t in byname[s][1]['targets']: visit(s,t)
res={'scripts':{k:sorted(v) for k,v in scripts.items()},'inferred':sorted(inferred),'unresolved':sorted(unresolved),'missing_target':sorted(missing_target),'carets':sorted(carets)}
out=sys.argv[0].replace('target-script-closure2.py','../🗑️generated/e2erecheck-tmp/closure2.json')
os.makedirs(os.path.dirname(out),exist_ok=True)
json.dump(res,open(out,'w',encoding='utf8'),ensure_ascii=False,indent=1)
print(len(seen),'tasks; scripts',len(scripts),'osdev inferred',len(inferred),'unresolved projects',len(unresolved),'missing explicit targets',len(missing_target),'carets',len(carets))
for k in sorted(missing_target)[:60]: print('MISSING',k)
for k in sorted(unresolved)[:60]: print('UNRESOLVED',k)
