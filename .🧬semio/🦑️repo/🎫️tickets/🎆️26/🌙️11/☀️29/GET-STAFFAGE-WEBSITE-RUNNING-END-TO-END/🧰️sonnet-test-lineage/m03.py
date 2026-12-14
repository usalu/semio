"""🧭️ List staffage paths whose last g1-m03 event was a delete or a different put than the local file, with the later events of other origins."""
import json,os,sys,time,hashlib,collections
T=os.path.dirname(os.path.abspath(__file__))+'/../'
R='/Users/ueli/Documents/semio/';S='🎓️teaching/🏛️architecture/🧍️staffage/'
ev=collections.defaultdict(list)
for l in open(T+'🗑️generated/sonnet-test-lineage/events.jsonl','rb'):
    try:e=json.loads(l)
    except Exception: continue
    if e['path'].startswith(S): ev[e['path']].append(e)
key=lambda e:tuple(int(x) for x in e['hlc'].split('-',2)[:2])
out=[]
for p,es in ev.items():
    es.sort(key=key)
    m=[e for e in es if e['hlc'].endswith('g1-m03')]
    if not m: continue
    lm=m[-1]
    try: loc=hashlib.sha256(open(R+p,'rb').read()).hexdigest()
    except Exception: loc=None
    later=[e for e in es if key(e)>key(lm) and not e['hlc'].endswith('g1-m03')]
    if lm['operation']=='delete' and loc is not None and later: out.append(('DEL-RESURRECTED',p,loc,None,later))
    if lm['operation']=='put' and loc not in (None,lm['sha256']) and later: out.append(('M03-DIFFERS',p,loc,lm['sha256'],later))
for k,p,l,s,later in out:
    print(k,p[len(S):],'local',l[:6],'m03',(s or '-')[:6],'later',[(e['hlc'].split('-',2)[2][3:],e['operation'][:3],(e.get('sha256') or '')[:6],'b' if e.get('base') else 'blind') for e in later][-3:])
json.dump([(k,p,l,s) for k,p,l,s,_ in out],open(T+'🗑️generated/sonnet-test-lineage/m03.json','w'),ensure_ascii=False)
