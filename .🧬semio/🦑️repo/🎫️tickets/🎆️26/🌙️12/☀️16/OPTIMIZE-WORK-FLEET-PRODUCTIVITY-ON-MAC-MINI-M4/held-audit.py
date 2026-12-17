import json,hashlib,os,sys,collections,time,calendar
root='/Users/ueli/Documents/semio'
since=int(sys.argv[1]) if len(sys.argv)>1 else 1797501600000
def sha(p):
    try:
        h=hashlib.sha256()
        with open(p,'rb') as f:
            while True:
                b=f.read(1<<20)
                if not b:break
                h.update(b)
        return h.hexdigest()
    except FileNotFoundError:return None
    except IsADirectoryError:return 'dir'
rows=[]
with open(root+'/.cache/f/held-stale.jsonl','rb') as f:
    f.seek(0,2);size=f.tell();f.seek(max(0,size-45_000_000));f.readline()
    for l in f:
        try:r=json.loads(l)
        except:continue
        if r.get('wallMs',0)>=since and r.get('reason')=='publish-held':rows.append(r)
print('rows',len(rows))
cur={}
cls=collections.Counter();ex=collections.defaultdict(list)
byk={}
for r in rows:byk[(r['origin'],r['path'])]=r
print('unique origin/path',len(byk))
per=collections.Counter(o for o,_ in byk)
print(per)
for (o,p),r in byk.items():
    if r.get('operation')!='put':cls[(o,'delete')]+=1;continue
    if p not in cur:cur[p]=sha(os.path.join(root,p))
    c=cur[p]
    k='missing' if c is None else 'applied(cur==row)' if c==r['sha256'] else 'cur==heldHead' if c==r.get('head') else 'other(newer)'
    k2=k+('/basenull' if r.get('base') is None else '')
    cls[(o,k2)]+=1;ex[(o,k2)].append(p)
for k,v in sorted(cls.items()):print(k,v)
json.dump({f'{k[0]}|{k[1]}':v[:40] for k,v in ex.items()},open('🗑️generated/held-audit-examples.json','w'),ensure_ascii=False,indent=0)
