"""Compares the path packages reachable from a workspace's members with its Cargo.lock: missing packages, wrong versions, missing or surplus dependency names."""
import os,re,sys,collections
import json,subprocess
B=subprocess.Popen(['/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun','-e','for await(const p of console){try{console.log(JSON.stringify(Bun.TOML.parse(await Bun.file(p).text())))}catch(e){console.log(JSON.stringify({__error:String(e),__path:p}))}}'],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
L='/Users/ueli/Documents/semio/';C={}
def load(p):
    if p not in C:
        B.stdin.write((p+'\n').encode());B.stdin.flush();C[p]=json.loads(B.stdout.readline())
        if '__error' in C[p]:print('PARSE',C[p])
    return C[p]
def run(w):
    base=os.path.dirname(L+w);W=load(L+w);wd=W['workspace'].get('dependencies',{});wp=W['workspace'].get('package',{})
    lock=load(base+'/Cargo.lock');by=collections.defaultdict(list)
    for p in lock['package']:by[p['name']].append(p)
    todo=[os.path.normpath(os.path.join(base,m)) for m in W['workspace']['members']];mem=set(todo);seen={};wrong=[];gone=[]
    if 'package' in W:todo.append(base);mem.add(base)
    while todo:
        d=os.path.normpath(todo.pop())
        if d in seen:continue
        f=d+'/Cargo.toml'
        if not os.path.isfile(f):gone.append(os.path.relpath(f,L));continue
        m=load(f);pk=m.get('package',{})
        r=pk.get('workspace');rr=os.path.normpath(os.path.join(d,r)) if r else None
        if d in mem and rr and rr!=os.path.normpath(base):wrong.append((os.path.relpath(d,L),os.path.relpath(rr,L)))
        deps={}
        tabs=[(k,m.get(k,{})) for k in('dependencies','build-dependencies','dev-dependencies')]+[(k,t.get(k,{})) for t in m.get('target',{}).values() for k in('dependencies','build-dependencies','dev-dependencies')]
        inh=rr==os.path.normpath(base) or (rr is None and d in mem)
        for k,t in tabs:
            if k=='dev-dependencies' and d not in mem:continue
            for n,v in t.items():
                v={'version':v} if isinstance(v,str) else dict(v);b=d
                if v.get('workspace'):
                    if not inh:
                        q=load(rr+'/Cargo.toml')['workspace'].get('dependencies',{}).get(n,{}) if rr else {};b=rr or d
                    else:q=wd.get(n,{});b=base
                    q={'version':q} if isinstance(q,str) else dict(q);v={**q,**{x:y for x,y in v.items() if x!='workspace'}}
                name=v.get('package',n);deps[name]=v
                if 'path' in v:todo.append(os.path.join(b,v['path']))
        ver=pk.get('version','0.0.0')
        if isinstance(ver,dict):
            o=wp if inh else (load(rr+'/Cargo.toml')['workspace'].get('package',{}) if rr else {});ver=o.get('version','0.0.0')
        seen[d]=(pk.get('name'),ver,deps)
    miss=[];ver=[];dif=[]
    for d,(n,v,deps) in seen.items():
        if n not in by:miss.append((n,os.path.relpath(d,L)));continue
        e=[p for p in by[n] if 'source' not in p] or by[n]
        if not any(p['version']==v for p in e):ver.append((n,v,[p['version'] for p in e]))
        have={x.split(' ')[0] for p in e for x in p.get('dependencies',[])};opt={x for x,y in deps.items()}
        a,b=sorted(opt-have),sorted(have-opt)
        if a or b:dif.append((n,'not in lock',a,'surplus in lock',b))
    print('=====',w,'members',len(mem),'reached',len(seen),'lock packages',len(lock['package']));print('manifest gone',gone);print('wrong workspace',wrong);print('MISSING',len(miss));[print('  ',x) for x in miss];print('version',ver[:10]);print('DIFF',len(dif));[print('  ',x) for x in dif[:40]]
    if w.startswith('🧰️'):json.dump({'seen':{d:[n,v,sorted(x)] for d,(n,v,x) in seen.items()},'mem':sorted(mem)},open('lock/fw.json','w'))
    names={x[0] for x in seen.values()};print('path packages in lock nobody reaches',[p['name'] for p in lock['package'] if 'source' not in p and p['name'] not in names][:20])
for w in sys.argv[1:]:run(w)
B.stdin.close()
