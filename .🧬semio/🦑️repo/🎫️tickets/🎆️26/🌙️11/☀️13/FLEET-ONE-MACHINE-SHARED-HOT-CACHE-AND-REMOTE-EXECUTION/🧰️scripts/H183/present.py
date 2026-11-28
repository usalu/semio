import json,glob,collections,os,time
R="/Users/ueli/Documents/semio/.cache/b/r/m/u/"
by=collections.defaultdict(list);allk={}
for f in glob.glob(R+"x/p*.jsonl")+[R+"x/e5auto.jsonl"]:
    for l in open(f):
        try:r=json.loads(l)
        except:continue
        if r.get('kind')=='miss':by[r['key']].append(r);allk[r['key']]=r['atMs']
now=time.time()*1000
def present(k):return os.path.exists(R+"e/"+k[:2]+"/"+k)
rep=[k for k,v in by.items() if len(v)>1]
print("keys compiled twice+",len(rep),"entry present now",sum(present(k) for k in rep))
single=[k for k,v in by.items() if len(v)==1]
age=collections.Counter()
for k in single:
    h=(now-allk[k])/3600e3
    b='<6h' if h<6 else '<24h' if h<24 else '<72h' if h<72 else '<7d' if h<168 else '>=7d'
    age[(b,present(k))]+=1
print(sorted(age.items()))
