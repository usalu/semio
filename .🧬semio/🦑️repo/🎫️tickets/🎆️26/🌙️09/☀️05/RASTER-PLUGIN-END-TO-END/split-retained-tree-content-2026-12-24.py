import json,os,re,subprocess
M='🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree'
NODES=M+'/🍃️nodes'
W='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine'
WG=W+'/🎯️targets/🧊️wgpu'
CRATES=[('canvas',NODES+'/🧊️canvas-content','semio-ui-retained-tree-canvas-content','the paged canvas content of retained scenes',['serde','serde_json']),
        ('paint',NODES+'/🎨️paint-content','semio-ui-retained-tree-paint-content','the paged paint content of retained scenes',['serde_json'])]
def read(p): return open(p,encoding='utf-8').read()
def write(p,t):
    os.makedirs(os.path.dirname(p) or '.',exist_ok=True); open(p,'w',encoding='utf-8').write(t)
def sub(p,a,b,n=1):
    s=read(p); assert s.count(a)==n,(p,a,s.count(a)); write(p,s.replace(a,b))
def rel(to,frm): return os.path.relpath(to,frm)

for kind,home,name,what,external in CRATES:
    pkg=home+'/📦️packages/🦀️rust'; assert not os.path.exists(pkg)
    fw=lambda d:rel('🧰️framework/🔨️modules/'+d,pkg)
    deps=''
    if 'serde' in external: deps+='serde = { version = "1.0.219", features = ["derive"] }\n'
    deps+='serde_json = "1.0.140"\n'
    deps+=f'ui_contract = {{ path = "{fw("🖱️ui/🧬️contract/📦️packages/🦀️rust")}", package = "semio-ui-contract" }}\n'
    deps+=f'ui_scene = {{ path = "{fw("🖱️ui/🎬️scene/📦️packages/🦀️rust")}", package = "semio-ui-scene" }}\n'
    write(pkg+'/Cargo.toml',f'''[package]
workspace = "{rel('🧰️framework',pkg)}"
name = "{name}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "semio-ui-retained-tree - {what}"

[package.metadata.semio]
role = "framework"
id = "{name.removeprefix('semio-')}"

[package.metadata.semio.rust-source-boundary]
maxSourceBytes = 262144
maxSourceFiles = 32
maxActiveLines = 4000

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
{deps}''')
    write(pkg+'/📋️project.json',json.dumps({'name':'@semio-tech/'+name.removeprefix('semio-')+'-rs','tags':['scope:framework','language:rust']},indent=2)+'\n')

sub(NODES+'/🦀️.rs','#[path = "🧊️canvas-content/🦀️.rs"]\npub mod canvas_content;\n\n#[path = "🎨️paint-content/🦀️.rs"]\npub mod paint_content;\n\n','')
sub(M+'/🦀️.rs','pub use semio_ui_retained_tree_tree::canvas_content;\n','')
sub(M+'/🦀️.rs','pub use semio_ui_retained_tree_tree::paint_content;\n','')
routing=M+'/🔀️reconcile/🧾️record-routing-and-actions/🦀️.rs'
s=read(routing).replace('crate::canvas_content::','semio_ui_retained_tree_canvas_content::').replace('crate::paint_content::','semio_ui_retained_tree_paint_content::'); write(routing,s)
for f in [W+'/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🗃️scene-state/🦀️.rs',
          W+'/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🗃️scene-state/🖱️canvas-gestures-input-kit-and-chrome/🦀️.rs',
          W+'/🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🧩️engine-surface-attach/🖌️paint-editor-and-composite/🦀️.rs',
          W+'/🧱️elements/⚙️EngineCanvas/🧪️tests/🖌️wgpu-paint2d-engine/🚚️image-content-laws/🦀️.rs']:
    s=read(f); n=s.replace('semio_ui_retained_tree::canvas_content::','semio_ui_retained_tree_canvas_content::').replace('semio_ui_retained_tree::paint_content::','semio_ui_retained_tree_paint_content::'); assert n!=s,f; write(f,n)

def dependency(manifest,after,kinds):
    lines=''
    for kind,home,name,*_ in CRATES:
        if kind in kinds: lines+=f'{name} = {{ path = "{rel(home+"/📦️packages/🦀️rust",os.path.dirname(manifest))}" }}\n'
    s=read(manifest); m=re.search(r'^'+re.escape(after)+r' = .*\n',s,re.M); assert m,(manifest,after)
    write(manifest,s[:m.end()]+lines+s[m.end():])
dependency(NODES+'/📦️packages/🦀️rust/Cargo.toml','semio-ui-retained-tree-reveal-grace',['canvas','paint'])
dependency(WG+'/🎭️scene-state/📦️packages/🦀️rust/Cargo.toml','semio-ui-retained-tree',['canvas','paint'])
dependency(WG+'/🔗️engine-attach/📦️packages/🦀️rust/Cargo.toml','semio-ui-retained-tree',['paint'])
dependency(WG+'/🪜️engine-attach-tests-2/📦️packages/🦀️rust/Cargo.toml','semio-ui-retained-tree',['paint'])

members=''.join(f'    "{home.removeprefix("🧰️framework/")}/📦️packages/🦀️rust",\n' for _,home,*_ in CRATES)
line='    "🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/📦️packages/🦀️rust",\n'
sub('🧰️framework/Cargo.toml',line,members+line)

p='📋️build-owners.json'; text=read(p)
anchor='    {\n      "name": "@semio-tech/ui-retained-tree-rs",'
entries=''
for _,home,name,*_ in CRATES:
    root=home+'/📦️packages/🦀️rust'
    entry={'name':'@semio-tech/'+name.removeprefix('semio-')+'-rs','root':root,'manifest':root+'/📋️project.json','packages':[]}
    entries+='    '+json.dumps(entry,ensure_ascii=False,indent=2).replace('\n','\n    ')+',\n'
sub(p,anchor,entries+anchor); json.loads(read(p))

p='🔒️dependencies.json'; lines=read(p).split('\n'); tree=f'"{NODES}/📦️packages/🦀️rust/Cargo.toml"'
data=json.loads('\n'.join(lines))
def lists(node,path=()):
    if isinstance(node,list):
        if f'{NODES}/📦️packages/🦀️rust/Cargo.toml' in node: yield path,node
        for i,v in enumerate(node): yield from lists(v,path+(i,))
    elif isinstance(node,dict):
        for k,v in node.items(): yield from lists(v,path+(k,))
found=list(lists(data))
print('dependency lists naming the tree crate:',[path for path,_ in found])
i=0; positions=[at for at,l in enumerate(lines) if l.strip().rstrip(',')==tree]
assert len(positions)==len(found)
for at,(path,_) in reversed(list(zip(positions,found))):
    label=json.dumps([str(x) for x in path])
    entry=data
    used=None
    for step in path[:-1]:
        entry=entry[step]
        if isinstance(entry,dict) and 'name' in entry: used=entry['name']
    assert used,(path,'no dependency name')
    indent=lines[at][:len(lines[at])-len(lines[at].lstrip())]
    for _,home,name,what,external in CRATES:
        if used not in external: continue
        row=f'{indent}"{home}/📦️packages/🦀️rust/Cargo.toml",'
        j=at
        while lines[j-1].strip().startswith('"🧰️') and lines[j-1].strip() > row.strip(): j-=1
        while lines[j].strip().startswith('"') and lines[j].strip().rstrip(',') < row.strip().rstrip(','): j+=1
        lines.insert(j,row)
text='\n'.join(lines); json.loads(text); write(p,text)

p=WG+'/🏗️compiler/🌐️wasm/🧪️tests/🧫️fixtures/🔣️.json'; text=read(p)
block=lambda manifest,name:f'    {{\n      "manifest": "{manifest}",\n      "name": "{name}"\n    }},\n'
own=block(NODES+'/📦️packages/🦀️rust/Cargo.toml','semio-ui-retained-tree-tree')
if own in text:
    canvas,paint=CRATES
    text=text.replace(own,block(paint[1]+'/📦️packages/🦀️rust/Cargo.toml',paint[2])+own+block(canvas[1]+'/📦️packages/🦀️rust/Cargo.toml',canvas[2]))
    json.loads(text); write(p,text)

def entry_of(text,name):
    m=re.search(r'\[\[package\]\]\nname = "'+re.escape(name)+r'"\nversion = "[^"]*"\n(?:source = .*\n(?:checksum = .*\n)?)?(?:dependencies = \[\n(?:.*\n)*?\]\n)?',text)
    return m
def edit_deps(text,name,add=(),remove=()):
    m=entry_of(text,name)
    if not m: return text,False
    body=m.group(0); head,_,rest=body.partition('dependencies = [\n')
    deps=rest.split(']\n')[0].splitlines() if rest else []
    deps=[d for d in deps if d.strip().strip(',').strip('"').split(' ')[0] not in remove]
    for a in add:
        if f' "{a}",' not in deps: deps.append(f' "{a}",')
    deps.sort(key=lambda d:d.strip().strip(',').strip('"').split(' '))
    new=head+('dependencies = [\n'+'\n'.join(deps)+'\n]\n' if deps else '')
    return text[:m.start()]+new+text[m.end():],True
def plain(text,name):
    found=re.findall(r'^ "('+re.escape(name)+r'(?: [^"]+)?)",$',entry_of(text,'semio-ui-retained-tree-tree').group(0),re.M)
    return found[0]
canvas,paint=CRATES[0][2],CRATES[1][2]
locks=subprocess.run(['grep','-rl','--include=Cargo.lock','name = "semio-ui-retained-tree-tree"','.'],capture_output=True,text=True).stdout.split('\n')
for lock in filter(None,locks):
    text=read(lock)
    version=re.search(r'name = "semio-ui-retained-tree-tree"\nversion = "([^"]*)"',text).group(1)
    for _,home,name,what,external in CRATES:
        deps=[plain(text,d) for d in (['serde'] if 'serde' in external else [])+['serde_json']]+['semio-ui-contract','semio-ui-scene']
        block='[[package]]\nname = "'+name+'"\nversion = "'+version+'"\ndependencies = [\n'+''.join(f' "{d}",\n' for d in sorted(deps,key=lambda d:d.split(' ')))+']\n\n'
        later=[m for m in re.finditer(r'\[\[package\]\]\nname = "([^"]+)"',text) if m.group(1)>name]
        text=text[:later[0].start()]+block+text[later[0].start():]
    text,_=edit_deps(text,'semio-ui-retained-tree-tree',add=[canvas,paint])
    text,_=edit_deps(text,'semio-renderer-wgpu-scene-state',add=[canvas,paint])
    text,_=edit_deps(text,'semio-renderer-wgpu-engine-attach',add=[paint])
    text,_=edit_deps(text,'semio-renderer-wgpu-engine-attach-tests-2',add=[paint])
    write(lock,text)
print('locks rewritten:',len(list(filter(None,locks))))
pixel=['semio-framework-trace','semio-framework-value-testing-allocator']
locks=subprocess.run(['grep','-rl','--include=Cargo.lock','name = "semio-framework-pixels-tests"','.'],capture_output=True,text=True).stdout.split('\n')
for lock in filter(None,locks):
    text=read(lock)
    text,_=edit_deps(text,'semio-framework-pixels',remove=pixel)
    text,_=edit_deps(text,'semio-framework-pixels-tests',add=['semio-framework-value-testing-allocator'])
    write(lock,text); print('pixels lock:',lock)
