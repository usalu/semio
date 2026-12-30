"""🎯️ Orders the files of a worker that still have to be compared: first those written there at a time for which the journals name no version of the path that could have arrived just before (likely own edits), then the rest. Writes two listings. Usage: likely-own.py <m06> <folder of the running comparison> <listing>"""
import glob,json,os,sys,time,collections,bisect
S=os.path.expanduser('~/.local/share/semio/');R='/Users/ueli/Documents/semio/';m,D,W=sys.argv[1:4];K=sys.argv[4] if len(sys.argv)>4 else ''
F=json.load(open(W))['files'];done={l.split('\t',1)[0] for l in open(S+D+'/manifest.tsv',encoding='utf-8').read().split('\n')[1:] if l}
since=int(os.environ['SINCE_MS']);cand={}
for p,(s,w) in F.items():
    if p in done or s>1048576: continue
    try: l=os.stat(R+p)
    except OSError: cand[p]=(s,w,0);continue
    if l.st_size!=s: cand[p]=(s,w,0)
    elif not os.environ.get('ONLY_DIFFERENT') and w>=since and abs(l.st_mtime*1000-w)>=1: cand[p]=(s,w,1)
ev=collections.defaultdict(list)
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    if '/._' in f: continue
    for l in open(f,errors='replace'):
        i=l.find('"path":"')
        if i<0: continue
        try:d=json.loads(l)
        except ValueError: continue
        if d.get('path') in cand: ev[d['path']].append((int(d['hlc'].split('-')[0]),d['hlc'].split('-',2)[2],d.get('bytes')))
own={};rest={};c=collections.Counter()
for p,(s,w,k) in cand.items():
    es=[e for e in ev[p] if e[1]!='g1-'+m and e[0]<=w+60000]
    near=[e for e in es if e[2]==s and w-e[0]<36*3600*1000] if k else [e for e in es if e[2]==s]
    if near: rest[p]=[s,w];c['a version of this size arrived before']+=1
    else: own[p]=[s,w];c['likely own, '+('equal size' if k else 'other size or not on live')]+=1
print(m,len(cand),dict(c),'own MB',round(sum(v[0] for v in own.values())/1e6,1),flush=True)
for n,X in(('own',own),('rest',rest)): json.dump({"dirs":[],"files":X,"other":[],"errors":[],"left":{}},open(S+f'{m}{K}-likely-{n}.json','w'),ensure_ascii=False)
