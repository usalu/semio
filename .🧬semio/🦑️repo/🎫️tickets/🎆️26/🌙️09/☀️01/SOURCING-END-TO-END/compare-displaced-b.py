import os,time,difflib
ROOT="/Users/ueli/Documents/semio";LOST=f"{ROOT}/.cache/f/lost";SINCE=time.mktime((2026,12,14,9,50,0,0,0,-1))
best={}
for name in os.listdir(LOST):
  d=os.path.join(LOST,name)
  try: b=os.stat(d).st_birthtime
  except OSError: continue
  if b<SINCE: continue
  for base,_,files in os.walk(d):
    for f in files:
      p=os.path.join(base,f);rel=os.path.relpath(p,d)
      if rel not in best or b>best[rel][0]: best[rel]=(b,p)
for rel,(b,p) in sorted(best.items()):
  live=os.path.join(ROOT,rel)
  if not os.path.isfile(live): print("NOLIVE",rel);continue
  L=open(p,encoding="utf8",errors="replace").read().splitlines();V=open(live,encoding="utf8",errors="replace").read().splitlines()
  sm=difflib.SequenceMatcher(None,V,L,autojunk=False);add=rem=0
  for op,i1,i2,j1,j2 in sm.get_opcodes():
    if op in("replace","delete"):rem+=i2-i1
    if op in("replace","insert"):add+=j2-j1
  lm=time.strftime("%H:%M",time.localtime(os.stat(p).st_mtime));vm=time.strftime("%H:%M",time.localtime(os.stat(live).st_mtime))
  print(f"{'EQ' if add==rem==0 else 'SUP' if rem==0 else 'SUB' if add==0 else 'MIX'} +{add} -{rem} lost@{lm} live@{vm} {rel}")
