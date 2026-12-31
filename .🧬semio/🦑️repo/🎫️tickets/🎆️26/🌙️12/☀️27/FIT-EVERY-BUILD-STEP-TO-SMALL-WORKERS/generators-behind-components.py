"""🧬️ Lists the owned generators whose files the hub's component crates compile: follows path dependencies (no dev ones) like the build graph, reads only."""
import functools,json,os,tomllib,time,collections,sys
T=os.path.dirname(os.path.abspath(__file__));R=os.getcwd()
con=json.load(open('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json'))['generatorContracts']
memo={}
def man(d):
    if d not in memo:
        p=os.path.join(R,d,'Cargo.toml');memo[d]=tomllib.load(open(p,'rb')) if os.path.exists(p) else None
    return memo[d]
@functools.cache
def ws(d):
    m=man(d);w=m.get('package',{}).get('workspace')
    if w:return os.path.normpath(os.path.join(d,w))
    while True:
        m=man(d or '.')
        if m and 'workspace' in m:return d or '.'
        if d in('','.'):return '.'
        d=os.path.dirname(d)
@functools.cache
def kids(d):
    m=man(d);tabs=[m]+list(m.get('target',{}).values());out=[]
    for t in tabs:
        for k in('dependencies','build-dependencies'):
            for n,s in t.get(k,{}).items():
                if not isinstance(s,dict):continue
                if s.get('workspace'):
                    w=ws(d);s=(man(w) or {}).get('workspace',{}).get('dependencies',{}).get(n);base=w
                else:base=d
                if isinstance(s,dict) and 'path' in s:out.append(os.path.normpath(os.path.join(base,s['path'])))
    return out
def closure(d):
    seen=set();st=[d];miss=[]
    while st:
        x=st.pop()
        if x in seen:continue
        if man(x) is None:miss.append(x);continue
        seen.add(x);st+=kids(x)
    return seen,miss
rows=[l.rstrip('\n').split('\t') for l in open(sys.argv[1] if len(sys.argv)>1 else T+'/hub-component-projects-2026-12-31.txt') if l.strip()]
use=collections.defaultdict(list);missing=set()
for name,root in rows:
    c,m=closure(root);missing|=set(m)
    for k,v in con.items():
        if c&set(v.get('nativeConsumers',[])):use[k].append(name)
print('components',len(rows),'missing manifests',len(missing),list(missing)[:3])
allc=set().union(*[closure(r)[0] for _,r in rows]);print('crates reached',len(allc))
for k,v in sorted(use.items(),key=lambda x:-len(x[1])):
    c=con[k];proj,tgt=c['target'].rsplit(':',1);pj=json.load(open(c['ownerPath']+'/📋️project.json')) if os.path.exists(c['ownerPath']+'/📋️project.json') else {}
    t=pj.get('targets',{}).get(tgt,{})
    print('\n##',k,'|',c['target'],'| components',len(v),v if len(v)<4 else '')
    print('  command',t.get('options',{}).get('command') or t.get('command'),'| cwd',t.get('options',{}).get('cwd'),'| dependsOn',t.get('dependsOn'))
    for o in c.get('outputRoots',[]):
        p=o['path'];n=0;new=old=None
        if os.path.isdir(p):
            fs=[os.path.join(a,f) for a,_,g in os.walk(p) for f in g];n=len(fs);ts=[os.path.getmtime(f) for f in fs]
        elif os.path.exists(p):n=1;ts=[os.path.getmtime(p)]
        else:ts=[]
        print('  out',p,o.get('inclusion'),'files',n,[time.strftime('%d.%m %H:%M',time.localtime(x)) for x in ([min(ts),max(ts)] if ts else [])])
