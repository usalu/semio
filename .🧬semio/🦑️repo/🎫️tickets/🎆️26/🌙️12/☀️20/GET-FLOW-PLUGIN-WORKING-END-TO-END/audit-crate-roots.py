import glob,pathlib,re,tomllib
root=pathlib.Path.cwd(); queue=[root/'Cargo.toml',root/'🧰️framework/Cargo.toml']; seen=set(); matches=[]
pattern=re.compile(r'^(?:\ufeff)?(?:[ \t\r\n]|//[^\n]*(?:\n|$))*use\s+super\s*::')
while queue:
 p=queue.pop().resolve()
 if p in seen or not p.is_file(): continue
 seen.add(p)
 try: data=tomllib.loads(p.read_text())
 except Exception: continue
 ws=data.get('workspace',{})
 for m in ws.get('members',[]): queue.extend(pathlib.Path(x)/'Cargo.toml' for x in glob.glob(str(p.parent/m)))
 def walk(v):
  if isinstance(v,dict):
   if isinstance(v.get('path'),str): queue.append((p.parent/v['path']/'Cargo.toml').resolve())
   for x in v.values(): walk(x)
  elif isinstance(v,list):
   for x in v: walk(x)
 for k in ('dependencies','dev-dependencies','build-dependencies','target'): walk(data.get(k,{}))
 walk(ws.get('dependencies',{}))
 lib=data.get('lib',{}).get('path')
 if isinstance(lib,str):
  source=(p.parent/lib).resolve()
  try:
   if pattern.match(source.read_bytes()[:16384].decode('utf-8',errors='replace')): matches.append((data.get('package',{}).get('name'),p,source))
  except OSError: pass
print('SCANNED',len(seen),'MATCHES',len(matches))
for name,manifest,source in sorted(matches,key=lambda x:str(x[1])): print(name,manifest.relative_to(root),source.relative_to(root))
