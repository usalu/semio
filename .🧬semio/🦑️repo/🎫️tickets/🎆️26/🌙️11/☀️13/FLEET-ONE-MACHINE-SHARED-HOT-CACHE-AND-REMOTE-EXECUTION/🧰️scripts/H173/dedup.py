import os,re,json,sys
CAS="/Users/ueli/.cache/semio/cas/v1/o";U="/Users/ueli/Documents/semio/.cache/b/r/m/u";V="/Users/ueli/Documents/semio/.cache/b/p/m/fleet/cache-server/v1/main/ac"
H=re.compile(r'^[0-9a-f]{64}$')
def walk(o,out):
    if isinstance(o,dict):
        for v in o.values():walk(v,out)
    elif isinstance(o,list):
        for v in o:walk(v,out)
    elif isinstance(o,str) and H.match(o):out.add(o)
unit=set();n=0
for d in ("e","r"):
    for dp,_,fs in os.walk(f"{U}/{d}"):
        for f in fs:
            try:walk(json.load(open(f"{dp}/{f}")),unit);n+=1
            except Exception:pass
pat=re.compile(rb'\x0a\x40([0-9a-f]{64})');acd=set();m=0
for dp,_,fs in os.walk(V):
    for f in fs:
        try:acd.update(x.decode() for x in pat.findall(open(f"{dp}/{f}","rb").read()));m+=1
        except OSError:pass
sz={}
def size(h):
    if h not in sz:
        try:sz[h]=os.stat(f"{CAS}/{h[:2]}/{h[2:]}").st_size
        except OSError:sz[h]=None
    return sz[h]
def tot(s):return sum(size(h) or 0 for h in s)
inter=unit&acd
print("unit entries",n,"unit digests",len(unit),"on disk",sum(size(h) is not None for h in unit),"bytes",round(tot(unit)/1e9,2),"GB")
print("ac entries",m,"ac digests",len(acd),"on disk",sum(size(h) is not None for h in acd),"bytes",round(tot(acd)/1e9,2),"GB")
print("intersection",len(inter),"bytes",round(tot(inter)/1e9,2),"GB")
print("union bytes",round(tot(unit|acd)/1e9,2),"GB; double counted when held is subtracted from cap and ac blobs counted against bound:",round(tot(inter)/1e9,2),"GB")
