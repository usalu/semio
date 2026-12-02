import pathlib,tomllib,os
root=pathlib.Path('C:/semio')
lock=tomllib.loads((root/'✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.lock').read_text('utf-8'))
packages={p['name']:p for p in lock['package'] if 'source' not in p}
for directory, dirs, files in os.walk(root):
 dirs[:]=[d for d in dirs if not d.startswith('.') and d not in ('node_modules','target')]
 if 'Cargo.toml' not in files: continue
 path=pathlib.Path(directory)/'Cargo.toml'
 if any(part.startswith('.') for part in path.relative_to(root).parts): continue
 try: data=tomllib.loads(path.read_text('utf-8')); package=data.get('package',{}); name=package.get('name')
 except Exception: continue
 if name not in packages: continue
 actual=set()
 for section in ('dependencies','build-dependencies'):
  for key,val in data.get(section,{}).items(): actual.add(('semio-framework-pack' if key == 'pack' else val.get('package',key)) if isinstance(val,dict) else key)
 locked={d.split(' ')[0] for d in packages[name].get('dependencies',[])}
 missing=actual-locked
 if missing: print(name, sorted(missing), str(path))


