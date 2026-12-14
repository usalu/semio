import json,glob,os,hashlib,subprocess,sys,collections
R='/Users/ueli/Documents/semio'
S='🎓️teaching/🏛️architecture/🧍️staffage/'
TK='.🧬semio/🦑️repo/🎫️tickets/'
SINCE=1796774400000
def rel(p): return p.startswith(S) or (p.startswith(TK) and 'STAFFAGE' in p.split('/')[6] if p.count('/')>5 else False)
def hk(h):
    a=h.split('-'); return (int(a[0]),int(a[1]),a[2])
ev=collections.defaultdict(list)
def add(path,sha,hlc,src,op='put'):
    if hk(hlc)[0]>=SINCE and rel(path): ev[path].append((hk(hlc),hlc,sha,src,op))
for f in glob.glob('/Volumes/semio-store/v1/origins/*/segments/*.jsonl'):
    o=f.split('/')[5]
    for l in open(f,errors='replace'):
        try: d=json.loads(l)
        except: continue
        if 'path' in d and 'hlc' in d: add(d['path'],d.get('sha256'),d['hlc'],o,d.get('operation','put'))
for l in open(R+'/.cache/f/held-stale.jsonl'):
    d=json.loads(l)
    add(d['path'],d['sha256'],d['hlc'],'held-stale:'+d['origin'])
lost={}
for h in os.listdir(R+'/.cache/f/lost'):
    for dp,dn,fn in os.walk(R+'/.cache/f/lost/'+h):
        for n in fn:
            p=os.path.join(dp,n); r=os.path.relpath(p,R+'/.cache/f/lost/'+h)
            if rel(r):
                lost.setdefault(r,[]).append((h,p))
def sha(p):
    try: return hashlib.sha256(open(p,'rb').read()).hexdigest()
    except Exception: return None
out=[]
paths=set(ev)|set(lost)
for p in sorted(paths):
    e=sorted(ev.get(p,[]))
    live=sha(R+'/'+p)
    head=''
    out.append(dict(path=p,live=live,head=head,events=[(x[1],x[2],x[3],x[4]) for x in e],lost=[x[0] for x in lost.get(p,[])]))
json.dump(out,open(sys.argv[1],'w'),ensure_ascii=False)
print(len(out))
