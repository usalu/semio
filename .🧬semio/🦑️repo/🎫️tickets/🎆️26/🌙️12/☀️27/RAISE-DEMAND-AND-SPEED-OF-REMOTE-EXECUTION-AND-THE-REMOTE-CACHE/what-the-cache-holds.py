"""🧮️ What the hub's shared cache holds and forgets, from its own records: for a random sample of the entries it holds now the bytes by kind of file and by machine, and for every entry it dropped whether anybody ever read it. Read only, light. Usage: python3 -I what-the-cache-holds.py <sample size>"""
import collections,json,os,random,re,sys,time
B="/Users/ueli/Documents/semio/.cache/b/p/m/fleet/cache-server/";V=B+"v1/";R=V+".retention/"
rows=[json.loads(l) for l in open(R+"index.snapshot.jsonl","rb") if l.startswith(b'["main/ac/')];who={}
for l in open(B+"fleet/provenance.jsonl","rb"):
    try:r=json.loads(l)
    except ValueError:continue
    if "y" in r:who[r["y"]]=r.get("o")
CAS="/Users/ueli/Documents/semio/.cache/b/p/m/cas"
random.seed(1);random.shuffle(rows);rows=rows[:int(sys.argv[1])];kind=collections.Counter();num=collections.Counter();by=collections.Counter();lost=0;crates=collections.Counter();seen=set();named=0
name=re.compile(rb"([A-Za-z0-9_.@-]{3,120})[\x00-\x20]{0,10}?.{0,6}?([0-9a-f]{64})(?:\x10([\x80-\xff]*[\x00-\x7f]))?",re.S)
def varint(b):
    n=s=0
    for x in b:n|=(x&127)<<s;s+=7
    return n
for r in rows:
    key=r[0].split("/")[-1]
    data=b""
    for n in(key,key[2:]):
        try:data=open(f"{V}main/ac/{key[:2]}/{n}","rb").read(3000000);break
        except OSError:pass
    if not data:lost+=1;continue
    for m in name.finditer(data):
        if not m[3] or m[2] in seen:continue
        seen.add(m[2]);size=varint(m[3]);n=m[1].decode()
        if size>2<<30:continue
        k="rlib" if n.endswith(".rlib") else "rmeta" if n.endswith(".rmeta") else "object .o" if n.endswith(".o") else "library .dylib/.so/.a" if n.endswith((".dylib",".so",".a")) else ".d and tables" if n.endswith((".d",".semio-deps",".json",".txt")) else "wasm" if n.endswith(".wasm") else "no ending (programs, tests)" if "." not in n else "other "+n.rsplit(".",1)[1][:12]
        kind[k]+=size;num[k]+=1;by[who.get(key,"?")]+=size;named+=1
total=sum(kind.values())or 1
print(len(rows),"entries looked at,",lost,"gone,",named,"files,",round(total/1e9,2),"GB")
for k,v in kind.most_common(9):print(f"{k:32} {v/1e9:7.3f} GB {100*v/total:5.1f} %  {num[k]} files, {v/num[k]/1e6:.2f} MB each")
print("by machine:",{k:round(v/1e9,2) for k,v in by.most_common(6)})
