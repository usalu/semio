from pathlib import Path
import concurrent.futures, hashlib, runpy
w=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END"); a=runpy.run_path(str(w/'wfc-live-link-reconcile.py')); read=a['read']; r=a['mods']; 
events=Path('🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events')
table=r/'🔌️plugin/🪟️window-kits/📊️table'
groups=((events,('table-keyboard.rs',)),(table,('frozen-axis.rs','frozen-axis-test.rs')))
paths=[base/name for base,names in groups for name in ('🦀️.rs',*names)]
def f(machine):
 d=read(machine,paths); got={}
 for base,names in groups:
  same=(base/'🦀️.rs').read_bytes()==d.get(str(base/'🦀️.rs'))
  for n in names:
   b=d.get(str(base/n));
   if b: got[n]=(base,b,same)
 return machine,got
with concurrent.futures.ThreadPoolExecutor(12) as pool:
 g=list(pool.map(f,['g1-m02','g1-m03','g1-m05','g1-m06','g1-m07','g1-m08','g1-m10','g1-m11','g1-m16','g1-m17','g1-m21','g1-m22']))
for m,got in g:
 print(m,[(n,same,hashlib.sha256(b).hexdigest(),len(b)) for n,(base,b,same) in got.items()])
for base,names in groups:
 for n in names:
  c=[(m,got[n][1]) for m,got in g if n in got and got[n][2]]
  if not c: print('Unowned',n);continue
  if len(set(b for m,b in c))!=1: print('Conflicting peers',n,[m for m,b in c]);continue
  p=base/n
  try:
   with p.open('xb') as f: f.write(c[0][1])
  except FileExistsError: pass
  print('Restored',p,c[0][0])
