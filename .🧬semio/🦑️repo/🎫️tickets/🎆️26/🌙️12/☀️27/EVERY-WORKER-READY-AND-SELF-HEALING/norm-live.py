"""✅ Is norm whole: for every file of a norm stage, does live hold the stage's text, and does the newest journal entry carry it (sent) or not yet. Usage: norm-live.py <stage>"""
import collections,glob,hashlib,json,os,sys,time
D=os.path.expanduser('~/.local/share/semio/')+sys.argv[1];R='/Users/ueli/Documents/semio/';B=json.load(open(D+'/stage.json'))['bases'];h=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.isfile(p) else None;last={}
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    if time.time()-os.path.getmtime(f)>30*86400: continue
    for l in open(f,errors='replace'):
        if '📕️norm' in l or '🎡️play' in l or 'hub/' in l:
            try:e=json.loads(l)
            except ValueError: continue
            if e['path'] in B and e['hlc']>last.get(e['path'],('',))[0]: last[e['path']]=(e['hlc'],e.get('sha256'))
C=collections.Counter();X=[]
for p,v in B.items():
    s=h(D+'/tree/'+p);l=h(R+p);j=last.get(p,(None,None));k=('live = stage' if l==s else 'live = old base' if l==v else 'live another' if l else 'live absent','journal = stage' if j[1]==s else 'journal other' if j[1] else 'no entry in 30 days');C[k]+=1
    if k[0]!='live = stage': X.append((k,p[-110:],(l or '')[:8],(s or '')[:8]))
print(time.strftime('%T'),len(B));[print('  ',n,k) for k,n in C.most_common()];[print('    ',x) for x in X[:10]]
