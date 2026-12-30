"""🤫️ When did m08 last write in norm, and is it quiet? Lists the norm folders in which it wrote in the last day, one small call. Usage: norm-quiet.py"""
import collections,json,os,subprocess,time
U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');D=set();T=time.time()
for l in open(U+'m08.saved.tsv').read().split('\n')[1:]:
    c=l.split('\t')
    if len(c)>5 and '📕️norm' in c[0] and int(c[2])>(T-30*3600)*1000: D.add(c[0].rsplit('/',1)[0])
D=sorted(D)[:2000];t=subprocess.run(['repo','fleet','mesh','call','g1-m08','listing','--input=-','--json','--language=en'],input=json.dumps({'dirs':D},ensure_ascii=False).encode(),capture_output=True,timeout=110,env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'},cwd='/Users/ueli/Documents/semio').stdout.decode()
F=[(e[3],r['dir']+'/'+e[0]) for r in json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]['result']['rows'] for e in r.get('entries') or [] if e[1]=='f'];F.sort()
f=lambda w:time.strftime('%d. %H:%M:%S',time.localtime(w/1000));print(time.strftime('%T'),len(D),'folders, last writing in norm:',[(f(w),p[-90:]) for w,p in F[-5:]]);print('per hour today:',sorted(collections.Counter(time.strftime('%d. %H',time.localtime(w/1000)) for w,_ in F if w>(T-14*3600)*1000).items()))
