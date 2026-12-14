"""🔙 Find staffage paths whose journal head is a g1-m05 write that dropped the contract markers of its base."""
import json,os,time,collections,hashlib
T=os.path.dirname(os.path.abspath(__file__))+'/../'
R='/Users/ueli/Documents/semio/'
cl={x['path']:x for x in json.load(open(T+'🗑️generated/sonnet-test-lineage/classify.json'))}
ev=collections.defaultdict(list)
for l in open(T+'🗑️generated/sonnet-test-lineage/events.jsonl','rb'):
    try:e=json.loads(l)
    except Exception: continue
    ev[e['path']].append(e)
def blob(s): return open('/Volumes/semio-store/v1/blobs/%s/%s'%(s[:2],s),'rb').read().decode('utf8','replace')
def sc(t): return (t.lstrip().startswith('@capability'),'defineTestAdapter' in t,'@id-' in t)
out=[]
for p,x in cl.items():
    h=x['head']
    if not h or x['cls']=='local-only': continue
    puts=[e for e in ev[p] if e['operation']=='put']
    hp=[e for e in puts if e['sha256']==h]
    if not hp: continue
    e=max(hp,key=lambda e:int(e['hlc'].split('-')[0]))
    if e['hlc'].split('-',2)[2]!='g1-m05' or not e.get('base'): continue
    try: bt=blob(e['base']);ht=blob(h)
    except Exception: continue
    if sum(sc(bt))>sum(sc(ht)): out.append(dict(path=p,cls=x['cls'],local=x['local'],head=h,base=e['base'],baseScore=sc(bt),headScore=sc(ht),when=time.strftime('%d %H:%M',time.localtime(int(e['hlc'].split('-')[0])/1000))))
json.dump(out,open(T+'🗑️generated/sonnet-test-lineage/reverts.json','w'),ensure_ascii=False,indent=1)
print(len(out))
for o in out: print(o['cls'][:5],o['path'].split('staffage/')[1],o['when'],o['baseScore'],o['headScore'],'local==base' if o['local']==o['base'] else ('local==head' if o['local']==o['head'] else 'local other'))
