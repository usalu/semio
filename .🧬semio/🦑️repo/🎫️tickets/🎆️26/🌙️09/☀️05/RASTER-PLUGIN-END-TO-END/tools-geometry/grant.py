import pathlib,difflib,sys,json,hashlib
rel='🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🧬️schema/🔣️.json'
f=pathlib.Path(rel); old=f.read_text(encoding='utf-8')
a='"semio_hub_raster_component", "target": "wasm32-wasip2", "measuredMegabytes": 3831, "budgetMegabytes": 4608'
assert old.count(a)==1
new=old.replace(a,a.replace('3831','4577')); json.loads(new); f.write_text(new,encoding='utf-8')
t=pathlib.Path(sys.argv[1]); p=t/'link-grant-measured-4577-on-l2n.patch'
p.write_text(''.join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),'a/'+rel,'b/'+rel)),encoding='utf-8')
z=t/'freeze-l2n-2026-12-24.py'; s=z.read_text(encoding='utf-8'); q='"pending-growth-and-link-4608-on-l2n"'; assert q in s; s=s.replace(q,q+', "%s"'%p.name[:-6],1)
i=s.index('\n]',s.index('PATCHED = [\n'))
z.write_text(s[:i].rstrip(',')+',\n    ("%s", "%s"),'%(p.name,hashlib.sha256(p.read_bytes()).hexdigest())+s[i:],encoding='utf-8')
print('ok')
