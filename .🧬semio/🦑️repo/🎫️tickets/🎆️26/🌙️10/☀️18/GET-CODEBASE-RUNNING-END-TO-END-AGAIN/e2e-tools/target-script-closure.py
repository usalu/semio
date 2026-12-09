import json,subprocess,re,os,sys
root='/Users/ueli/Documents/semio'
files=subprocess.run(['git','ls-files','-co','--exclude-standard','*project.json'],cwd=root,capture_output=True,text=True).stdout.split('\n')
files=[f for f in files if f.endswith('project.json') and 'node_modules' not in f and '.🧬semio' not in f]
byname={}
for f in files:
    try: d=json.load(open(os.path.join(root,f),encoding='utf8'))
    except Exception as e: continue
    byname[d.get('name')]=(f,d)
start=['@semio-tech/semio-tech-play','@semio-tech/mit-bestand-demonstrator','@teaching/architecture-course']
seen=set(); scripts={}; unresolved=set(); inferred=set()
def visit(proj,target):
    key=proj+':'+target
    if key in seen: return
    seen.add(key)
    if proj not in byname: unresolved.add(key); return
    f,d=byname[proj]
    t=d.get('targets',{}).get(target)
    if t is None: inferred.add(key); return
    opts=t.get('options',{})
    cmd=opts.get('command')
    if cmd:
        m=re.search(r'bun\s+"?(\./[^"\s]+|[^"\s]+\.ts)"?',cmd)
        if m:
            cwd=opts.get('cwd') or os.path.dirname(f)
            p=os.path.normpath(os.path.join(cwd if not os.path.isabs(cwd) else cwd, m.group(1))) if not m.group(1).startswith('🧰') else m.group(1)
            if not m.group(1).startswith('./'): p=m.group(1)
            scripts.setdefault(p,set()).add(key)
    for dep in t.get('dependsOn',[]):
        if isinstance(dep,dict): continue
        if dep.startswith('^'): continue
        if ':' in dep: p2,t2=dep.rsplit(':',1)
        else: p2,t2=proj,dep
        visit(p2,t2)
for s in start:
    for t in byname[s][1]['targets']:
        visit(s,t)
print(len(seen),'tasks; scripts',len(scripts),'inferred',len(inferred),'unresolved projects',len(unresolved))
json.dump({'scripts':{k:sorted(v) for k,v in scripts.items()},'inferred':sorted(inferred),'unresolved':sorted(unresolved)},open(sys.argv[1],'w',encoding='utf8'),ensure_ascii=False,indent=1)
