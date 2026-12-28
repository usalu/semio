import glob,json,os,time
from concurrent.futures import ThreadPoolExecutor
now=time.time();cut=(now-3*3600)*1000;O='/Users/Shared/semio-store/v1/origins/'
def one(f):
    out={};m=f.split('/origins/')[1].split('/')[0]
    with open(f,encoding='utf8',errors='replace') as h:
        for l in h:
            try:j=json.loads(l)
            except ValueError:continue
            if j.get('operation')!='put' or int(j['hlc'].split('-')[0])<cut:continue
            k=(m,j['path']);a=out.setdefault(k,[0,0]);a[0]+=1;a[1]+=j.get('bytes') or 0
    return out
F=[f for f in glob.glob(O+'*/segments/*.jsonl') if now-os.path.getmtime(f)<3*3600]
T={}
with ThreadPoolExecutor(6) as p:
    for r in p.map(one,F):
        for k,(n,b) in r.items():a=T.setdefault(k,[0,0]);a[0]+=n;a[1]+=b
per={}
for (m,p),(n,b) in T.items():a=per.setdefault(m,[0,0]);a[0]+=n;a[1]+=b
print('last 3 h per sender:');[print(f'  {m:10} {n:6} puts {b/1e6:8.0f} MB') for m,(n,b) in sorted(per.items(),key=lambda x:-x[1][1])]
print('largest repeaters:')
for (m,p),(n,b) in sorted(T.items(),key=lambda x:-x[1][1])[:24]:print(f'  {m:10} {n:4}x {b/1e6:7.0f} MB  …{p[-110:]}')
