import pathlib, tomllib
root=pathlib.Path.cwd()
work=root/'✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model'
wd=tomllib.loads((work/'Cargo.toml').read_text())['workspace']['dependencies']
roots=['semio-framework-value','semio-framework-job','semio-plugin','semio-s-artifact-energy-model-snapshot','semio-s-artifact-energy-model-native-mutations-lifecycle','semio-s-artifact-energy-model-editor-file-transfer']
stack=[]
for name in roots:
 spec=wd[name]; assert isinstance(spec,dict) and 'path' in spec,(name,spec); stack.append((work/spec['path']/'Cargo.toml').resolve())
stack.append(root/'🧰️framework/🔨️modules/🌱️value/📸️snapshot/👁️read/📦️packages/🦀️rust/Cargo.toml')
seen={}; edges=0; inherited=0; registry=set()
while stack:
 p=stack.pop()
 if p in seen: continue
 d=tomllib.loads(p.read_text());name=d['package']['name'];seen[p]=name
 assert name!='semio-s-artifact-energy-model-editor',p
 for group in [d,*d.get('target',{}).values()]:
  for kind in ('dependencies','build-dependencies'):
   for alias,spec in group.get(kind,{}).items():
    if isinstance(spec,str):registry.add(alias);continue
    origin=p.parent
    if spec.get('workspace'):
     explicit=d['package'].get('workspace'); candidates=[p.parent/explicit] if explicit else p.parent.parents
     found=None
     for folder in candidates:
      file=folder/'Cargo.toml'
      if file.is_file():
       w=tomllib.loads(file.read_text()).get('workspace',{}).get('dependencies',{})
       if alias in w:found=(folder,w[alias]);break
     assert found,(p,alias);origin,spec=found;inherited+=1
     if isinstance(spec,str):registry.add(alias);continue
    if 'path' in spec:
     target=(origin/spec['path']/'Cargo.toml').resolve();assert target.is_file(),(p,alias,target);stack.append(target);edges+=1
    else:registry.add(alias)
print('Preview runtime/build closure:',len(seen),'packages,',edges,'path edges,',inherited,'workspace resolutions; editor owner absent')
print('Direct lower owners:',', '.join(roots));print('External registry dependency aliases:',len(registry))
