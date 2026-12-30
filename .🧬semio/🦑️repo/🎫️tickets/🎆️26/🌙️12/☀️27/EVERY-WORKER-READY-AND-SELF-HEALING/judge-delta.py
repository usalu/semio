"""⚖️ Judges only what is new: rows of `<m>.saved.tsv` without a judgement for the same path and text, and rows whose file on live has changed since. Everything else keeps its judgement. Uses `one` of change-sets' judge-list.py. Hub files only. Usage: judge-delta.py <m08>"""
import collections,glob,hashlib,importlib.util,json,os,sys,time
U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');R='/Users/ueli/Documents/semio/';m=sys.argv[1];s=importlib.util.spec_from_file_location('j',U+'judge-list.py');J=importlib.util.module_from_spec(s);s.loader.exec_module(J);t0=time.time();f=U+m+'.judged.json'
O={(r['path'],r['sha256']):r for r in (json.load(open(f)) if os.path.exists(f) else [])};T=[l.split('\t') for l in open(U+m+'.saved.tsv',encoding='utf-8').read().split('\n')[1:]];T=[c for c in T if len(c)>5 and c[4]!='earlier'];keep=[];new=[]
def live(p):
    try:return hashlib.sha256(open(R+p,'rb').read()).hexdigest()
    except OSError:return None
for c in T:
    o=O.get((c[0],c[1]));l=live(c[0])
    same=o is not None and (l==o.get('live') if o.get('live') else l is None if o['state'] in('new','deleted-since','head-not-on-live') else l==c[1] if o['state']=='equal-now' else l not in(None,c[1]) and o['state'] in('old-version',))
    if same: o['mtimeMs']=float(c[2]);keep.append(o)
    else: new.append(c)
want={c[0] for c in new};V={}
if new:
    for g in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
        if '/._' in g: continue
        for l in open(g,encoding='utf-8',errors='replace'):
            try:e=json.loads(l)
            except ValueError: continue
            if e.get('path') in want and e.get('hlc'): V.setdefault(e['path'],[]).append((e['hlc'],g.split('/')[-3],e.get('sha256') if e.get('operation')=='put' else None))
    for v in V.values(): v.sort()
N=[J.one((c[0],c[1],float(c[2]),c[5],V.get(c[0],[]))) for c in new]
json.dump(keep+N,open(f+'.part'+str(os.getpid()),'w'),ensure_ascii=False);os.replace(f+'.part'+str(os.getpid()),f);print(time.strftime('%T'),m,'kept',len(keep),'judged',len(N),dict(collections.Counter(r['state'] for r in N)),round(time.time()-t0),'s')
