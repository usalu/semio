"""📚️ Sorts the reading list of the norm package: a file whose live text git's history already holds, or that another machine only put back after m08's version, is an old state; the rest has to be read. Splits the rest into bundles for two readers. Usage: read-sort.py"""
import collections,glob,hashlib,json,os,re,subprocess,time
S=os.path.expanduser('~/.local/share/semio/m08-bring-norm-stage/');R='/Users/ueli/Documents/semio/';L=json.load(open(S+'read.json'));W={r['path'] for r in L};V=collections.defaultdict(list);env={**os.environ,'GIT_CONFIG_COUNT':'1','GIT_CONFIG_KEY_0':'core.fsmonitor','GIT_CONFIG_VALUE_0':'false','GIT_OPTIONAL_LOCKS':'0'}
for g in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    if '/._' in g: continue
    for l in open(g,errors='replace'):
        if '📕️norm' in l:
            r=json.loads(l)
            if r['path'] in W: V[r['path']].append((r['hlc'],r['hlc'].split('-',2)[2],r.get('sha256')))
b=[]
for r in L: d=open(R+r['path'],'rb').read();r['now']=hashlib.sha256(d).hexdigest();b.append(hashlib.sha1(b'blob %d\0'%len(d)+d).hexdigest())
o=subprocess.run(['git','cat-file','--batch-check=%(objecttype)'],input='\n'.join(b).encode(),capture_output=True,cwd=R,env=env).stdout.decode().split('\n');c=collections.Counter();f=lambda h:time.strftime('%d. %H:%M',time.localtime(int(h[:13])/1000))
for r,k in zip(L,o):
    v=sorted(V[r['path']]);m=[x for x in v if x[1]=='g1-m08'];l=[x for x in v if x[2]==r['live']];r['history']=[(f(x[0]),x[1][3:],(x[2] or 'delete')[:8]) for x in v][-10:]
    r['verdict']='made by a tool' if r['made'] else "git holds live's text: the old committed state" if k=='blob' else 'read'
    if r['verdict']=='read' and m and l and l[0][0]>m[0][0] and int(l[0][0][:13])-int(m[0][0][:13])<3600e3: r['verdict']="read; put within the hour after m08's first version"
    c[r['verdict']]+=1
json.dump(L,open(S+'read.json','w'),ensure_ascii=False,indent=0);print(c.most_common());T=[r for r in L if r['verdict'].startswith('read')]
A=collections.defaultdict(list);[A['/'.join(r['path'].split('/')[2:5]) if r['path'].startswith('✏️s') else r['path'].split('/')[0]].append(r) for r in T];print([(k[-46:],len(v),collections.Counter(os.path.splitext(x['path'])[1] for x in v).most_common(3)) for k,v in sorted(A.items(),key=lambda x:-len(x[1]))])
