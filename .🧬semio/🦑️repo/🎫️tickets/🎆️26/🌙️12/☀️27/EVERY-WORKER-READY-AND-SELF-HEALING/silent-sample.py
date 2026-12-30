"""🧪️ Did a reset take files out of their folders on a silent machine? Compares up to N folders with files only that machine had (and edits it had) with its present listing: size and time. Reads change-sets' `g1-<m>.edits.json` or our `<m>.saved.tsv`; asks the machine two calls (listing, status). Usage: silent-sample.py <m22> [folders]"""
import json,os,random,subprocess,sys,time,collections
U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');m=sys.argv[1];n=int(sys.argv[2]) if len(sys.argv)>2 else 600;seed=int(sys.argv[3]) if len(sys.argv)>3 else 5;R=[];f=lambda t:time.strftime('%d. %H:%M',time.localtime(t/1000))
X={}
if os.path.exists(U+'g1-'+m+'.edits.json'):
    j=json.load(open(U+'g1-'+m+'.edits.json'));rows=[dict(v,path=k) for k,v in j['rows'].items()]
    for r in rows: X[r['path']]=(r['path'],r.get('state') or '?',int(r['mtimeMs']),None)
if os.path.exists(U+m+'.saved.tsv'):
    for l in open(U+m+'.saved.tsv').read().split('\n')[1:]:
        c=l.split('\t')
        if len(c)>5 and c[4]!='earlier' and (c[0] not in X or int(c[2])>X[c[0]][2]): X[c[0]]=(c[0],'new' if c[4]=='only-there' else 'edit',int(c[2]),None)
R=list(X.values())
D=collections.defaultdict(list)
for r in R:
    if r[0] and '/' in r[0]: D[r[0].rsplit('/',1)[0]].append(r)
K=random.Random(seed).sample(sorted(D),min(n,len(D)));env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'}
def call(v,q):
    t=subprocess.run(['repo','fleet','mesh','call','g1-'+m,v,*(['--input=-'] if q else []),'--json','--language=en'],input=json.dumps(q,ensure_ascii=False).encode() if q else None,capture_output=True,timeout=100,env=env,cwd='/Users/ueli/Documents/semio').stdout.decode();return json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]['result']
r=call('listing',{'dirs':K});H={x['dir']+'/'+e[0]:e for x in r['rows'] for e in x.get('entries') or []};A={x['dir'] for x in r['rows']};c=collections.Counter();ex=collections.defaultdict(list)
for d in K:
    if d not in A: c['folder not answered']+=1;continue
    for p,k,w,z in D[d]:
        e=H.get(p);s='GONE' if e is None else 'as it was' if not w or abs(e[3]-w)<2 else 'written again';c[k+': '+s]+=1
        if s!='as it was': ex[k+': '+s].append((p[-90:],f(w) if w else '-',f(e[3]) if e else '-'))
print(time.strftime('%H:%M:%S'),m,len(R),'rows,',len(K),'folders;',dict(c),flush=True)
for k,v in ex.items(): print('  ',k,len(v),v[:3])
away=[x for k,v in ex.items() if k.endswith('GONE') for x in v];code=1 if len(away)>10 else 0
s=call('status',None);b=(s.get('boot') or {}).get('facts') or {};print('reset',b.get('resync'),'lost',{k:(b.get('lost') or {}).get(k) for k in('rounds','files','bytes')},'free GiB',round(s['diskFreeBytes']/2**30,1))
sys.exit(code)
