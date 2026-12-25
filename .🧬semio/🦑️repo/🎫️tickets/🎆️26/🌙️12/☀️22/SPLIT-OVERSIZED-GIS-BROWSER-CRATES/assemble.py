"""🧺️ Merges the five work trees into one stage: refuses a file whose live version changed since its copy, stages live files through `repo land checkout`, and registers the new crates."""
import hashlib,json,os,pathlib,re,shutil,subprocess,sys
root=pathlib.Path(sys.argv[1]);ticket=pathlib.Path(__file__).parent;stage=ticket/'stage';tree=stage/'tree'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
staged,crates,errors={}, [],[]
for work in sorted((ticket/'work').iterdir()):
    bases={m[2].strip():m[1] for m in re.finditer(r'^(\S+)  (.+)$',(work/'bases.txt').read_text(),re.M)}
    for file in sorted(p for p in (work/'tree').rglob('*') if p.is_file()):
        path=str(file.relative_to(work/'tree'));live=root/path
        if len(path)>255:errors.append(f'path too long {path}')
        if path.endswith(('🧪️tests/🧫️fixtures/🔣️.json','🧪️tests/🧫️fixtures/schema.json')) and '🏗️compiler' in path:continue
        if path in staged:
            merged=ticket/'🗑️generated'/f'merged-{len(staged)}.rs';merged.parent.mkdir(exist_ok=True);result=subprocess.run(['diff3','-m',staged[path][1],live,file],capture_output=True)
            if result.returncode or sha(live)!=bases.get(path):errors.append(f'{path}: {staged[path][0].name} and {work.name} do not merge')
            merged.write_bytes(result.stdout);staged[path]=(work,merged);print('merged',path);continue
        base=bases.get(path)
        if live.exists():
            if base in (None,'new'):errors.append(f'{work.name}: no base for live file {path}')
            elif sha(live)!=base:errors.append(f'{work.name}: STALE {path}')
            elif sha(file)==base:continue
        elif base not in ('new',None):errors.append(f'{work.name}: vanished {path}')
        staged[path]=(work,file)
        if file.name=='Cargo.toml' and not live.exists():
            crates.append((re.search(r'^name = "([^"]+)"',file.read_text(),re.M)[1],str(pathlib.PurePosixPath(path).parent),json.loads((file.parent/'📋️project.json').read_text())['name']))
print('new crates',*crates,sep='\n  ')
if errors:sys.exit('\n'.join(errors))
if '--check' in sys.argv:sys.exit()
if stage.exists():shutil.rmtree(stage)
framework='🧰️framework/Cargo.toml';owners='📋️build-owners.json';fixture=next(str(p.relative_to(root)) for p in (root/'🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏗️compiler/🌐️wasm/🧪️tests').glob('*fixtures/🔣️.json'))
schema=str(pathlib.PurePosixPath(fixture).parent/'schema.json')
policy='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile';constraints=policy+'/📋️constraints/🔣️.json';profile=policy+'/🧪️tests/🦀️rust/🧫️fixtures/🔣️.json'
subprocess.run(['repo','land','checkout',str(stage),*[p for p in staged if (root/p).exists()],'Cargo.toml',framework,owners,fixture,schema,constraints,profile],cwd=root,check=True)
for path,(_,file) in staged.items():
    target=tree/path;target.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(file,target)
def member(path,prefix,key):
    file=tree/path;lines=file.read_text().split('\n');start=lines.index(key+' = [')+1;end=lines.index(']',start)
    for _,folder,_ in crates:
        row=f'    "{folder.removeprefix(prefix)}",'
        if row in lines[start:end]:continue
        at=next((i for i in range(start,end) if lines[i].startswith('    "') and '*' not in lines[i] and lines[i]>row),end);lines.insert(at,row);end+=1
    file.write_text('\n'.join(lines))
member('Cargo.toml','','members');member(framework,'🧰️framework/','exclude')
file=tree/owners;text=file.read_text();data=json.loads(text)
for _,folder,name in crates:
    rows=data['owners'];row={'name':name,'root':folder,'manifest':folder+'/📋️project.json','packages':[]}
    if not any(r['name']==name for r in rows):rows.insert(max(range(len(rows)),key=lambda i:(len(os.path.commonprefix([rows[i]['root'],folder])),i))+1,row)
file.write_text(json.dumps(data,ensure_ascii=False,indent=2)+('\n' if text.endswith('\n') else ''))
file=tree/fixture;text=file.read_text();before=json.loads(text)
def row(name,folder):return f'    {{\n      "manifest": "{folder}/Cargo.toml",\n      "name": "{name}"\n    }},\n'
for name,folder,_ in sorted(crates):
    if name.startswith('semio-renderer-wgpu-'):
        rows=[(m.start(),m[1]) for m in re.finditer(r'    \{\n      "manifest": "[^"\n]*",\n      "name": "(semio-renderer-wgpu-[^"]+)"\n    \}',text)]
        at=next(s for s,n in rows if n>name)
    else:at=re.search(r'    \{\n      "manifest": "[^"\n]*",\n      "name": "semio-os-flow-host-core"\n    \}',text).end()+2
    text=text[:at]+row(name,folder)+text[at:]
file.write_text(text);after=json.loads(text)
file=tree/schema;text=file.read_text()
for key in ('rendererPackages','domainPackages'):
    old,new=(f'"{key}": {{\n      "type": "array",\n      "minItems": {n},\n      "maxItems": {n},' for n in (len(before[key]),len(after[key])))
    if text.count(old)!=1:sys.exit(f'schema bound of {key} not found')
    text=text.replace(old,new)
file.write_text(text)
source,target='semio-os-flow-host-source','semio-os-flow-host-vocabulary'
for path in (constraints,profile):
    file=tree/path;text=file.read_text()
    text,n=re.subn(r'( *\{\n *"package": "SRC",\n *"optLevel": "2"\n *\},\n| *"profile\.[a-z]+\.package\.\\"SRC\\"\.opt-level=2",\n| *\[\n *"SRC",\n *"2"\n *\],\n)'.replace('SRC',source),lambda m:m[1]+m[1].replace(source,target),text)
    if n!=text.count(source):sys.exit(f'{path}: {n} of {text.count(source)} rows extended')
    json.loads(text);file.write_text(text);print('opt-level rows',n)
print('staged',sum(p.is_file() for p in tree.rglob('*')),'files in',stage)
