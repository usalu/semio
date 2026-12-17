import os,re,sys
ROOT="/Users/ueli/Documents/semio"
def ws_root(d):
  m=os.path.join(d,"Cargo.toml");s=open(m,encoding="utf8").read()
  r=re.search(r'^\[package\][^\[]*?^workspace\s*=\s*"([^"]+)"',s,re.M|re.S)
  if r: return os.path.normpath(os.path.join(d,r.group(1)))
  x=d
  while x.startswith(ROOT):
    x=os.path.dirname(x)
    if os.path.isfile(os.path.join(x,"Cargo.toml")) and "[workspace" in open(os.path.join(x,"Cargo.toml"),encoding="utf8").read(): return x
  return None
cache={}
def wdeps(w):
  if w not in cache:
    s=open(os.path.join(w,"Cargo.toml"),encoding="utf8").read()
    names=set(re.findall(r'^\[workspace\.dependencies\.([A-Za-z0-9_-]+)\]',s,re.M))
    blk=re.search(r'^\[workspace\.dependencies\]\n(.*?)(?=^\[)',s+"\n[",re.M|re.S)
    if blk: names|=set(re.findall(r'^([A-Za-z0-9_-]+)\s*=',blk.group(1),re.M))
    cache[w]=names
  return cache[w]
bad=0
for top in sys.argv[1:]:
  for b,ds,fs in os.walk(os.path.join(ROOT,top)):
    ds[:]=[d for d in ds if d not in("node_modules","target",".cache")]
    if "Cargo.toml" in fs and "[package]" in open(os.path.join(b,"Cargo.toml"),encoding="utf8").read():
      s=open(os.path.join(b,"Cargo.toml"),encoding="utf8").read()
      used=set(re.findall(r'^([A-Za-z0-9_-]+)\s*=\s*\{\s*workspace\s*=\s*true',s,re.M))
      if not used: continue
      w=ws_root(b)
      if not w or not os.path.isfile(os.path.join(w,"Cargo.toml")): continue
      miss=used-wdeps(w)
      if miss: bad+=1;print(os.path.relpath(b,ROOT)[:150],"->",os.path.relpath(w,ROOT),sorted(miss))
print("bad",bad)
