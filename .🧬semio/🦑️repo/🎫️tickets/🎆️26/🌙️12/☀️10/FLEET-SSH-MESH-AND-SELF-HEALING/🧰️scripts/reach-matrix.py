"""🧮 NxN reach matrix of the g1 fleet mesh from every origin's published probes (`<store>/v1/origins/<o>/mesh.json`)."""
import json,os,sys,time
store=sys.argv[1] if len(sys.argv)>1 else "/Users/Shared/semio-store"
root=os.path.join(store,"v1","origins");now=time.time()*1000
origins=sorted(o for o in os.listdir(root) if o.startswith("g1-"))
def load(o):
 try:return json.load(open(os.path.join(root,o,"mesh.json")))
 except Exception:return None
short=lambda o:o.replace("g1-","")[-3:]
print("from\\to "+" ".join(f"{short(o):>4}" for o in origins)+"   age")
for a in origins:
 m=load(a)
 if m is None:print(f"{short(a):>7} "+" ".join("   ." for _ in origins)+"   no mesh");continue
 probes=m.get("probes") or {};cells=[]
 for b in origins:
  if a==b:cells.append("   -");continue
  p=probes.get(b);cells.append("   ?" if p is None else "  ok" if p.get("ok") else f"{(p.get('reason') or 'x')[:4]:>4}")
 print(f"{short(a):>7} "+" ".join(cells)+f"  {round((now-m.get('wallMs',0))/60000)}m")
