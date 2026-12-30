"""🧪️ Are the new files of g1-m08 still in their folders? Asks two calls: a sample of folders with files only m08 has, against the saved list, and the status (reset order, lost folder)."""
import json,os,random,subprocess,sys,time
S=os.path.expanduser('~/.local/share/semio/');P=[]
for l in open(S+'unsealed-2026-12-29/m08.saved.tsv').read().split('\n')[1:]:
    c=l.split('\t')
    if len(c)>5 and c[4]=='only-there': P.append(c[0])
W=set(P);D=sorted({p.rsplit('/',1)[0] for p in P if '/' in p});D=random.Random(int(sys.argv[1]) if len(sys.argv)>1 else 7).sample(D,min(400,len(D)));env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'}
def call(v,q):
    t=subprocess.run(['repo','fleet','mesh','call','g1-m08',v,*(['--input=-'] if q else []),'--json','--language=en'],input=json.dumps(q,ensure_ascii=False).encode() if q else None,capture_output=True,timeout=110,env=env,cwd='/Users/ueli/Documents/semio').stdout.decode();return json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]['result']
r=call('listing',{'dirs':D});H={x['dir']+'/'+e[0] for x in r['rows'] for e in x.get('entries') or []};A={x['dir'] for x in r['rows']};K=[p for p in P if p.rsplit('/',1)[0] in A];gone=[p for p in K if p not in H]
print(time.strftime('%H:%M:%S'),'only-there files in the sample',len(K),'still there',len(K)-len(gone),'gone',len(gone),gone[:4],flush=True)
s=call('status',{});b=(s.get('boot') or {}).get('facts') or {};print('reset',b.get('resync'),'lost',{k:(b.get('lost') or {}).get(k) for k in('rounds','files','bytes')},'free GiB',round(s['diskFreeBytes']/2**30,1),'beat',b.get('beat'))
