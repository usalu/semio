import os,re,sys,collections
ROOT=sys.argv[1]
A=ROOT+'/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/'
RA=ROOT+'/✏️s/🔌️plugins/🖨️raster'
def strip(t): return re.sub(r'^[ \t]*//.*$','',t,flags=re.M)
src={}
for d,dn,fs in os.walk(RA):
    for f in fs:
        if f.endswith('.rs') and '🧪️' not in d[len(RA):]: src[os.path.join(d,f)]=strip(open(os.path.join(d,f),encoding='utf-8').read())
alltext='\n'.join(src.values())
def table(name):
    for p,t in src.items():
        m=re.search(r'\bconst[ \t]+'+name+r'\b[^=]*=[ \t]*&?\[(.*?)\];',t,re.S)
        if m: return m.group(1),p
    sys.exit('table missing '+name)
def firsts(name):
    body,_=table(name); 
    return [m for m in re.findall(r'\(\s*"([^"]+)"',body)]
consts=dict(re.findall(r'\bconst[ \t]+([A-Z][A-Z0-9_]*)[ \t]*:[^=]*?str[ \t]*=[ \t]*"([^"]*)"',alltext))
def ids_of(name):
    body,_=table(name); out=[]
    for tok in re.findall(r'"([^"]*)"|\b([A-Z][A-Z0-9_]+)\b',body): out.append(tok[0] or consts[tok[1]])
    return out
cm=src[A+'🎮️commands/🦀️.rs']
job=[m for m in re.findall(r'"([A-Za-z0-9:\-]+)"\s+as\s+"[^"]*"\s*=>',cm)]
asm=src[A+'🔌️app-assembly/🦀️.rs']
body=asm[asm.index('pub fn create_raster_app'):]
declared=[]; migrated=[]; keys=[]; described=[]; argd=[]
for kind,i in re.findall(r'\.(shell_command|mutation_command|command|raster_internal_command)\(\s*(?:raster_internal_command\(|semio_plugin::CommandDefinition::(?:bounded_catalog|new)\()?"([^"]+)"',body): declared.append(i)
for i in re.findall(r'\.action_interactive_job\("([^"]+)"',body): migrated.append(i)
for k,i in re.findall(r'\.keybinding(?:_with_args)?\("([^"]*)",\s*"([^"]+)"',body): keys.append((k,i))
for i in re.findall(r'\.action_describe\("([^"]+)"',body): described.append(i)
for i in re.findall(r'\.(?:command_args|action_use_when|action_destructive|action_audience)\("([^"]+)"',body): argd.append(i)
for tbl,mig in (('EXPORT_FORMAT_COMMANDS',True),('RASTER_STROKE_COMMANDS',True),('RASTER_GEOMETRY_COMMANDS',True),('RASTER_VIEW_AID_COMMANDS',True),('RASTER_VIEW_COMMANDS',True)):
    if tbl not in body: continue
    for i in firsts(tbl): declared.append(i); migrated.append(i); described.append(i)
body_v,_=table('RASTER_VIEW_COMMANDS')
for row in re.findall(r'\(\s*"([^"]+)".*?"([^"]*)"\s*\),?\s*$',body_v,re.M): 
    for k in row[1].split(): keys.append((k,row[0]))
for p,s in src.items():
    if '✏️editor/🎭️modes' in p and '🪟️windows' in p:
        for m in re.finditer(r'actions:\s*\[(.*?)\]\.into_iter\(\)',s,re.S):
            ids=re.findall(r'\(\s*"([^"]+)"',m.group(1))
            for i in ids:
                if i not in declared: declared.append(i); migrated.append(i)
tools=firsts('RASTER_TOOL_DEFINITIONS')
toolkeys=[(r[1],r[0]) for r in re.findall(r'\(\s*"([^"]+)".*?"([^"]*)"\s*\),?\s*$',table('RASTER_TOOL_DEFINITIONS')[0],re.M)]
for i in firsts('RASTER_LAYER_COMMAND_DESCRIPTIONS'): described.append(i)
bad=[]
def check(c,msg):
    if not c: bad.append(msg)
dup=lambda l:[k for k,v in collections.Counter(l).items() if v>1]
check(not dup(job),'duplicate generated command ids %s'%dup(job))
check(not dup(declared),'duplicate declared action/command ids %s'%dup(declared))
reserved={'undo','redo'}
for i in described+argd: check(i in declared,'description/args/use_when names undeclared action '+i)
for i in migrated: check(i in declared,'interactive_job names undeclared action '+i)
for k,i in keys: check(i in declared or i in reserved,'keybinding %s names undeclared action %s'%(k,i))
# factories
fac={}
for p,t in src.items():
    for m in re.finditer(r'ArtifactOwnedToolJobFactory for (?:[\w:]+::)?(\w+)(?:<\w+>)?\s*\{(.*?)\n\}',t,re.S):
        name,b=m.group(1),m.group(2)
        tm=re.search(r"const TOOL_IDS\s*:[^=]*=\s*&?(\[[^\]]*\]|[\w:]+)\s*;",b)
        v=tm.group(1)
        if v.startswith('['): tids=[x[0] or consts[x[1]] for x in re.findall(r'"([^"]*)"|\b([A-Z][A-Z0-9_]+)\b',v)]
        else: tids=ids_of(v.split('::')[-1])
        pm=re.search(r'const PUBLICATION_CONTRACTS\s*:[^=]*=\s*&?(\[.*?\]|[\w:]+)\s*;',b,re.S)
        pv=pm.group(1) if pm else '[]'
        if not pv.startswith('['): pv='['+table(pv.split('::')[-1])[0]+']'
        pubs=[]
        pv=re.sub(r'lanes\s*:\s*([A-Z][A-Z0-9_]+)\b',lambda m:'lanes: &['+table(m.group(1))[0]+']',pv)
        for e in re.finditer(r'ArtifactToolPublicationContract\s*\{\s*tool_id\s*(?::\s*([^,]+?))?\s*,\s*lanes\s*:\s*&\[([^\]]*)\]',pv):
            tid=e.group(1); tid=tid.strip('"') if tid and tid.startswith('"') else consts.get(tid,tid)
            pubs.append((tid,re.findall(r'ArtifactToolPublicationLane::(\w+)',e.group(2))))
        for x in re.findall(r'download\("([^"]+)"\)',pv): pubs.append((x,['HostOnly']))
        cl='Migrated' in (re.search(r'fn classification.*?\n?.*?(Migrated|BoundedSync|Forbidden)',t[:],re.S) or [''])[0]
        fac[name]=(tids,pubs,p)
registered=re.findall(r'registry\.register\((?:[\w]+::)*(\w+)::new',src[A+'🖥️app/🦀️.rs'])
for r in registered: check(r in fac,'registered factory without impl found: '+r)
ok={'Artifact','Config','WindowConfig','WindowTransient','HostOnly','Child','Interaction','EphemeralWrite'}
toolfac={}
for n in registered:
    if n not in fac: continue
    tids,pubs,p=fac[n]
    check(tids,n+': no tool ids')
    check(not dup(tids),n+': duplicate tool ids %s'%dup(tids))
    ids=[t for t,_ in pubs]
    check(not dup(ids),n+': duplicate publication contract %s'%dup(ids))
    check(set(ids)==set(tids),'%s: publication ids != tool ids: missing %s extra %s'%(n,sorted(set(tids)-set(ids)),sorted(set(ids)-set(tids))))
    for t,l in pubs:
        check(l,'%s: %s empty lanes'%(n,t))
        check(not('HostOnly' in l and len(l)!=1),'%s: %s HostOnly not alone %s'%(n,t,l))
        check(set(l)<=ok,'%s: %s lane without preparation factory %s'%(n,t,sorted(set(l)-ok)))
    for t in tids:
        check(t not in toolfac,'tool %s owned by two factories %s %s'%(t,toolfac.get(t),n)); toolfac[t]=n
# proofs
proofs=[]
for p,t in src.items():
    if '✏️editor' not in p: continue
    for m in re.finditer(r'bounded_first_step_tool_proofs!\s*\{',t):
        d=1;i=m.end()
        while d:
            d+={'{':1,'}':-1}.get(t[i],0); i+=1
        b=t[m.end():i-1]
        fm=re.search(r'factory\s*:\s*"(\w+)"',b)
        if not fm: continue
        f=fm.group(1)
        tm=re.search(r'tools\s*:\s*\[(.*?)\]',b,re.S)
        if tm: names=[x[0] or consts[x[1]] for x in re.findall(r'"([^"]*)"|\b([A-Z][A-Z0-9_]+)\b',tm.group(1))]
        else: names=[x[0] or consts[x[1]] for x in re.findall(r'(?:"([^"]+)"|\b([A-Z][A-Z0-9_]*)\b)\s*=>',b)]
        proofs+= [(n,f) for n in names]
pn=[n for n,_ in proofs]
check(not dup(pn),'tool proven twice %s'%dup(pn))
expected={i for i in job if i!='typed-command' and i in set(migrated)}
check(set(pn)==expected,'proofs != migrated generated commands: missing %s unexpected %s'%(sorted(expected-set(pn)),sorted(set(pn)-expected)))
for n,f in proofs:
    if n in toolfac: check(toolfac[n]==f,'proof of %s names %s, registered %s'%(n,f,toolfac[n]))
    else: check(False,'proof of %s names factory %s but no factory registers it'%(n,f))
for t in toolfac:
    if t in expected: check(t in pn,'registered tool %s has no proof'%t)
for t in toolfac:
    if t not in pn: print('note: registered without proof (not a generated migrated command):',t,'generated=',t in job,'migrated=',t in migrated)
print('note: declared migrated but not generated:',sorted(set(migrated)-set(job)))
print('note: generated but not migrated:',sorted(set(job)-set(migrated)))
print('note: generated not declared:',sorted(set(job)-set(declared)))
# tools / keys
check(not dup(tools),'duplicate tool ids %s'%dup(tools))
mode=''.join(t for p,t in src.items() if '🎭️modes/✏️edit/🦀️.rs' in p)
kd=collections.defaultdict(set)
for k,i in keys+toolkeys:
    for c in re.split(r'[,\s]+',k):
        if c: kd[c].add(i)
for k,v in kd.items(): 
    if len(v)>1: print('note: chord bound twice',k,sorted(v))
# sibling rows of one panel section builder never share a key
def closing(s,i,o,c):
    d=0
    while i<len(s):
        d+=(s[i]==o)-(s[i]==c)
        if d==0: return i
        i+=1
    return i
for p,s in src.items():
    if '✏️editor/📌️panels' not in p: continue
    rows=collections.Counter()
    for m in re.finditer(r'\bfor\s*\(\s*key\b[^)]*\)\s*in\s*\[',s):
        e=closing(s,m.end()-1,'[',']'); b=s.find('{',e); body=s[b:closing(s,b,'{','}')]
        if 'try_item' not in body: rows.update(re.findall(r'\(\s*"([a-zA-Z0-9_.\-]+)"\s*,',s[m.end():e]))
    rows.update(re.findall(r'\b(?:action|control)\(\s*"([a-zA-Z0-9_.\-]+)"',s))
    check(not [k for k,v in rows.items() if v>1],'sibling rows share a key in %s: %s'%(p.split('📌️panels/')[1],[k for k,v in rows.items() if v>1]))
print('job',len(job),'declared',len(declared),'migrated',len(migrated),'proofs',len(pn),'factories',len(registered),'keys',len(keys),'tools',len(tools))
for b in bad: print('VIOLATION',b)
print('violations',len(bad))
