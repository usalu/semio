"""🧭️ Says what a tool stage could start, new files included. STOP (exit 1): contract files of the installed repo (a native install on the hub), Rust and Cargo files of repo and every file such a Rust file takes in with include_str!/include_bytes! (workers judge their native repo stale), files of the shared worktree that are no tests (services of the sync may load anew). The line on the graph's version only warns: stages that move it make every stored graph record useless, so land them together. Usage, from the checkout root: python3 -I stage-reach.py <stage>… | --test
@see ../../☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/native-inputs.py"""
import hashlib,json,os,re,subprocess,sys,time
H=os.path.expanduser('~/.local/share/semio/');F='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/contract-files.txt'
TOPS=('🧰️framework/🛍️products/🦑️repo/🔨️modules','🧰️framework/🔨️modules/🏃️process');SKIP={'node_modules','target','dist','.cache','🗑️generated'}
TAKE=re.compile(r'include_(?:str|bytes)!\(\s*"([^"]+)"')
def taken(root='.'):
    out=set()
    for top in TOPS:
        for d,ds,fs in os.walk(os.path.join(root,top)):
            ds[:]=[x for x in ds if x not in SKIP]
            for f in fs:
                if f.endswith('.rs'):
                    for x in TAKE.findall(open(os.path.join(d,f),encoding='utf8',errors='replace').read()):out.add(os.path.relpath(os.path.normpath(os.path.join(d,x)),root))
    return out
def files(stage):
    j=json.load(open(stage+'/stage.json',encoding='utf8'));t=stage+'/tree/'
    return set(j['bases'])|set(j.get('deletes') or [])|{os.path.relpath(os.path.join(r,f),t) for r,_,fs in os.walk(t) for f in fs}
def reach(p,contract,native):
    code=[x for x in p if not x.startswith('.🧬semio/')]
    return {'contract':[x for x in code if x in contract],'rust':[x for x in code if '🦑️repo/' in x and x.endswith(('.rs','Cargo.toml','Cargo.lock'))],'native':[x for x in code if x in native],'worktree':[x for x in code if '🤝️shared-worktree/' in x and '🧪️tests/' not in x]}
LIB='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/'
AT=LIB+'🏗️build/🕸️graph/📥️inference/🔖️stamps/'
STAMPS,CORPUS,CORPUS_SCHEMA=AT+'🧬️schema/🔣️.json',AT+'🧮️conformance/🔣️.json',AT+'🧮️conformance/🧬️schema/🔣️.json'
def moves(paths,live,staged):
    """live(path) and staged(path) answer a file's text, None when there is none. Returns (file that moves a version or None, corpus file touched or None)."""
    of=lambda p:staged(p) if p in paths else live(p)
    protocol=lambda t:json.loads(t)['definitions']['Protocol']['const']
    before,after=protocol(live(STAMPS)),protocol(of(STAMPS))
    if before!=after:return STAMPS,None
    spec=re.compile(json.loads(of(CORPUS_SCHEMA))['definitions']['SourceProbe']['const']['expression'])
    imports=lambda t:None if t is None else sorted({next(g for g in m.groups() if g) for m in spec.finditer(t)})
    canon=lambda t:None if t is None else json.dumps(json.loads(t),sort_keys=True,ensure_ascii=False)
    was,now=(json.loads(t)['providers'] for t in (live(CORPUS),of(CORPUS)))
    corpus=None
    for name in after['derived']:
        if was.get(name)!=now.get(name):return CORPUS,None
        row=now[name]
        for key,read in (('schemas',canon),('entries',imports)):
            for x in row[key]:
                if LIB+x in paths and read(live(LIB+x))!=read(staged(LIB+x)):return LIB+x,None
        for x in sorted(paths):
            if x in [LIB+f for f in row['fixtures'].values()] or any(s in x for s in after['inferrers'][name]['sources']):corpus=x
    return None,corpus
def reader(root):
    def read(p):
        try:return open(os.path.join(root,p),encoding='utf8').read()
        except FileNotFoundError:return None
    return read
def stamps(paths,live,staged):
    """The graph stamps a stage has to do with: rows of (inferrer, True when the stage raises its stamp, the stage's program files that lie in its sources, records that go stale). Records: every owner for the scopes project and all, those with a Cargo manifest for native, none for environment (only the edges between projects)."""
    of=lambda p:staged(p) if p in paths else live(p);rows=lambda t:json.loads(t)['definitions']['Protocol']['const']['inferrers']
    before,after=rows(live(STAMPS)),rows(of(STAMPS));owners=[x['manifest'] for x in json.loads(live('📋️build-owners.json') or '{"owners":[]}')['owners']]
    count={'project':len(owners),'all':len(owners),'native':sum(m.endswith('Cargo.toml') for m in owners),'environment':0}
    out=[]
    for name in sorted(set(before)|set(after)):
        row=after.get(name) or before[name];raised=(before.get(name) or {}).get('stamp')!=(after.get(name) or {}).get('stamp')
        touched=sorted(p for p in paths if '🧪️tests/' not in p and any(x in p for x in row['sources']) and live(p)!=staged(p))
        if raised or touched:out.append((name,raised,touched,count[row['scope']]))
    return out
def stamp_stop(rows,why):
    """The names of raised stamps that stop the stage: all of them, none when `graphStampReason` of its stage.json says in at least 20 characters who allowed it and why."""
    return [] if isinstance(why,str) and len(why.strip())>=20 else [name for name,raised,_,_ in rows if raised]
def stamp_lines(rows,why=None):
    out=[]
    for name,raised,touched,records in rows:
        if raised:out.append(f'GRAPH STAMP RAISED: {name}, {records} stored project records go stale. '+('STOP. Lands only on the word of the coordinating session, gathered with others (31 December, 14:12); then the reason goes into stage.json as "graphStampReason"' if stamp_stop([(name,raised,touched,records)],why) else 'passed with the reason: '+why.strip()[:200]))
        else:out.append(f'graph stamp NOT raised, but {len(touched)} of its files change: {name} ('+', '.join(p[-60:] for p in touched[:3])+f'). If its output changes for the same inputs the stamp has to be raised, and {records} stored project records go stale; the author says which')
    return out
POLICY=LIB+'🏗️build/🔣️policy.json'
def policy_stop(paths,why):
    """The build policy file when a stage changes it without `policyReason` of at least 20 characters in its stage.json: every module of the stored import graph leans on the whole file, so a change makes the whole graph of every machine invalid."""
    return [POLICY] if POLICY in paths and len((why or '').strip())<20 else []
def test_policy():
    assert policy_stop([POLICY],None)==[POLICY]==policy_stop([POLICY],'short') and policy_stop([POLICY],'coordinating session, batch of 2 January')==[]==policy_stop([LIB+'🏗️build/🔣️other.json'],None)
def test_stamps():
    protocol=lambda a,b:json.dumps({'definitions':{'Protocol':{'const':{'derived':[],'inferrers':{'targets':{'stamp':a,'scope':'project','sources':['graph/targets/']},'rust':{'stamp':b,'scope':'native','sources':['graph/rust/']},'edges':{'stamp':'e/1','scope':'environment','sources':['graph/edges/']}}}}}})
    owners=json.dumps({'owners':[{'manifest':m} for m in ('a/Cargo.toml','b/Cargo.toml','c/📋️project.json')]});base={STAMPS:protocol('t/1','r/1'),'📋️build-owners.json':owners,'x/graph/targets/a.mjs':'1','x/graph/targets/🧪️tests/a.ts':'1','x/other.ts':'1','x/graph/edges/a.mjs':'1'}
    for name,change,want in [
        ('raised',{STAMPS:protocol('t/2','r/1'),'x/graph/targets/a.mjs':'2'},[('targets',True,1,3)]),
        ('raised for native projects',{STAMPS:protocol('t/1','r/2')},[('rust',True,0,2)]),
        ('forgotten',{'x/graph/targets/a.mjs':'2'},[('targets',False,1,3)]),
        ('only the edges',{'x/graph/edges/a.mjs':'2'},[('edges',False,1,0)]),
        ('a test or another file',{'x/graph/targets/🧪️tests/a.ts':'2','x/other.ts':'2'},[]),
        ('the same text',{'x/graph/targets/a.mjs':'1'},[])]:
        got=[(n,r,len(t),c) for n,r,t,c in stamps(set(change),base.get,{**base,**change}.get)];assert got==want,(name,got)
    rows=[('targets',True,[],3),('rust',False,['x'],2)];assert stamp_stop(rows,None)==['targets']==stamp_stop(rows,'too short') and stamp_stop(rows,'coordinating session, 2 January: gathered with four others')==[]
    assert 'STOP' in stamp_lines(rows)[0] and 'passed with the reason: coordinating' in stamp_lines(rows,'coordinating session, 2 January: gathered with four others')[0] and 'STOP' not in stamp_lines(rows)[1]
    assert 'RAISED' in stamp_lines([('targets',True,[],3)])[0] and '3 stored' in stamp_lines([('targets',False,['x'],3)])[0]
def line(paths,stage):
    by,corpus=moves(set(paths),reader('.'),reader(stage+'/tree'))
    if by:return 'moves the graph version: yes, by '+by[-95:]
    return 'moves the graph version: no (cannot see a change whose author did not raise the number)'+(' (corpus touched, its outputs decide: %s)'%corpus[-70:] if corpus else '')
def test_graph():
    protocol=lambda stamp:json.dumps({'definitions':{'Protocol':{'const':{'derived':['d'],'inferrers':{'d':{'stamp':stamp,'sources':['d-dir/']}}}}}})
    base={STAMPS:protocol('x/1'),CORPUS:json.dumps({'providers':{'d':{'entries':['d-dir/e.ts'],'schemas':['d-dir/s.json'],'fixtures':{'m':'f.json'}}}}),
          CORPUS_SCHEMA:json.dumps({'definitions':{'SourceProbe':{'const':{'expression':'from\\s*"([^"]+)"'}}}}),LIB+'d-dir/e.ts':'import a from "./a"\n1',LIB+'d-dir/s.json':'{"a":1,"b":2}',LIB+'f.json':'[]',LIB+'other.ts':'1'}
    for name,change,by,touched in [
        ('a bumped stamp',{STAMPS:protocol('x/2')},STAMPS,None),
        ('a reformatted schema',{LIB+'d-dir/s.json':'{ "b": 2, "a": 1 }'},None,LIB+'d-dir/s.json'),
        ('a changed schema',{LIB+'d-dir/s.json':'{"a":2}'},LIB+'d-dir/s.json',None),
        ('a new import of an entry',{LIB+'d-dir/e.ts':'import a from "./a"\nimport b from "./b"\n1'},LIB+'d-dir/e.ts',None),
        ('the body of an entry',{LIB+'d-dir/e.ts':'import a from "./a"\n2'},None,LIB+'d-dir/e.ts'),
        ('a fixture of the corpus',{LIB+'f.json':'[1]'},None,LIB+'f.json'),
        ('a file of no inferrer',{LIB+'other.ts':'2'},None,None)]:
        got=moves(set(change),base.get,{**base,**change}.get);assert got==(by,touched),(name,got)
    real=json.loads(reader('.')(STAMPS))['definitions']['Protocol']['const']['inferrers']
    assert re.fullmatch(r'semio\.graph-inferrer\.project-nodes/\d+',real['project-nodes']['stamp'])
    assert moves(set(),reader('.'),reader('.'))==(None,None)
U=os.path.expanduser('~/.local/share/semio/unsent-by-path.json')
def unsent(paths,stage,listing=None,now=None):
    """The lines to print: one with the count and the age of the list, then up to six files with their machines. A copy that already equals the stage's text is no hit."""
    day=lambda ms:time.strftime('%d.%m. %H:%M',time.localtime(ms/1000))
    if listing is None:
        try:listing=json.load(open(U,encoding='utf8'))
        except (OSError,ValueError):return ['held unsent by another machine: not known, the list is missing (unsent-by-path.py of change-sets makes it)']
    hits=[]
    for p in sorted(paths):
        try:mine=hashlib.sha256(open(os.path.join(stage,'tree',p),'rb').read()).hexdigest()
        except OSError:mine=None
        rows=[r for r in listing['paths'].get(p,[]) if r['sha256']!=mine]
        if rows:hits.append((p,rows))
    old=min(listing['copied'].items(),key=lambda x:x[1]) if listing['copied'] else None
    head=f"held unsent by another machine (no stop; look before landing, much of it is overtaken): {len(hits)}; list of {day(listing['madeAt'])}"+(f", oldest copy {old[0]} {day(old[1])}" if old else '')
    return [head]+['  '+', '.join(f"{r['machine']} {day(r['mtimeMs'])}" for r in rows)+'  '+p[-80:] for p,rows in hits[:6]]
def test_unsent():
    import tempfile
    with tempfile.TemporaryDirectory() as d:
        os.makedirs(d+'/tree/a');open(d+'/tree/a/x.ts','w').write('new');open(d+'/tree/a/y.ts','w').write('same')
        row=lambda m,t:{'machine':m,'sha256':hashlib.sha256(t.encode()).hexdigest(),'bytes':len(t),'mtimeMs':1798605224060}
        listing={'madeAt':1798666400000,'copied':{'g1-m05':1798578780000,'g1-m02':1798646460000},'paths':{'a/x.ts':[row('g1-m02','own'),row('g1-m08','new')],'a/y.ts':[row('g1-m08','same')],'b.ts':[row('g1-m03','other')]}}
        out=unsent({'a/x.ts','a/y.ts'},d,listing);assert len(out)==2 and ': 1; list of' in out[0] and 'g1-m05' in out[0] and 'g1-m02' in out[1] and 'g1-m08' not in out[1],out
        assert unsent({'c.ts'},d,listing)[0].count(': 0; list of')==1
def test():
    test_graph();test_unsent();test_stamps();test_policy()
    a='🧰️framework/🛍️products/🦑️repo/🔨️modules/'
    r=reach({a+'x/🦀️.rs',a+'x/a.json',a+'🤝️shared-worktree/b.ts',a+'🤝️shared-worktree/🧪️tests/b.ts','c.json',a+'x/fine.ts','.🧬semio/🦑️repo/🎫️tickets/n/🦀️.rs'},{'c.json'},{a+'x/a.json'})
    assert {k:len(v) for k,v in r.items()}=={'contract':1,'rust':1,'native':1,'worktree':1},r;assert sum(map(len,reach({a+'x/fine.ts'},set(),set()).values()))==0
    n=taken();assert len(n)>500,len(n);print('passes; the native repo takes in',len(n),'files')
if '--test' in sys.argv:test();sys.exit()
contract=set(open(F,encoding='utf8').read().split('\n'))-{''};native=taken();found=0
L='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/🗑️generated/sync-digest-now.txt'
listed={x.split('\t')[-1].strip() for x in open(L,encoding='utf8')} if os.path.exists(L) else None
for n in sys.argv[1:]:
    p=files(H+n);r=reach(p,contract,native);why=json.load(open(H+n+'/stage.json',encoding='utf8')).get('graphStampReason');raised=stamps(p,reader('.'),reader(H+n+'/tree'));stop=stamp_stop(raised,why);r.update({'stamp':stop} if stop else {});held=policy_stop(p,json.load(open(H+n+'/stage.json',encoding='utf8')).get('policyReason'));r.update({'build policy':held} if held else {});print('STOP ' if any(r.values()) else 'clean',n,len(p),'files:',', '.join(f'{k} {len(v)}' for k,v in r.items()))
    for k,v in r.items():
        for x in sorted(v)[:6]:print('     ',k,x[-95:])
    d=sorted(x for x in p if listed is not None and x in listed);print('      sync digest (no stop; weigh it, no restart seen from such changes on 30 December):','list missing' if listed is None else len(d),*[x[-70:] for x in d[:5]])
    print('      '+line(p,H+n))
    for x in stamp_lines(raised,why):print('      '+x)
    for x in unsent(p,H+n):print('      '+x)
    q=subprocess.run([sys.executable,'-I','.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/landing-steps.py',n],capture_output=True,text=True);print('      landing steps (slow machines get files in any order):',{0:'one',1:'MORE THAN ONE, land them apart',2:'A CIRCLE, no order is safe'}.get(q.returncode,'not judged'));[print('        '+x[:260]) for x in (q.stdout+(q.stderr if q.returncode not in (0,1,2) else '')).strip().splitlines()[:16] if q.returncode]
    found+=sum(map(len,r.values()))
sys.exit(found>0)
