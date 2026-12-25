"""Wires nest3d into the hub composition after nest2d has started once. Run from the repository root."""
import os
R='🌎️hub/🧩️compositions/🪺️nest'
C='🧩️compositions/🪺️nest'
def sub(path,old,new,count=1):
    t=open(path,encoding='utf-8').read()
    if new in t: return
    assert t.count(old)==count,(path,old,t.count(old))
    open(path,'w',encoding='utf-8').write(t.replace(old,new))
def copy(rel):
    src=os.path.join(R,rel.replace('🧊️3d','◻️2d')); dst=os.path.join(R,rel)
    if os.path.exists(dst): return
    t=open(src,encoding='utf-8').read()
    for a,b in [('◻️2d','🧊️3d'),('Nest2d','Nest3d'),('nest2d','nest3d'),('nest_2d','nest_3d'),('nest-2d','nest-3d'),('Nest 2d','Nest 3d')]:
        t=t.replace(a,b)
    os.makedirs(os.path.dirname(dst),exist_ok=True); open(dst,'w',encoding='utf-8').write(t)
for f in ['✏️editor/🦀️.rs','✏️editor/📦️packages/🦀️rust/Cargo.toml','👁️viewer/🦀️.rs','👁️viewer/📦️packages/🦀️rust/Cargo.toml','🦀️.rs','📦️packages/🦀️rust/Cargo.toml']:
    copy('🗃️apps/🧊️3d/'+f)
H='🌎️hub/Cargo.toml'
for d in ['✏️editor/📦️packages','👁️viewer/📦️packages','📦️packages']:
    two=f'    "{C}/🗃️apps/◻️2d/{d}/🦀️rust",\n'
    sub(H,two,two+two.replace('◻️2d','🧊️3d'))
for name,d in [('registration','📦️packages'),('editor-app','✏️editor/📦️packages'),('viewer-app','👁️viewer/📦️packages')]:
    line=f'semio-hub-nest-nest2d-{name} = {{ path = "{C}/🗃️apps/◻️2d/{d}/🦀️rust" }}\n'
    sub(H,line,line+line.replace('nest2d','nest3d').replace('◻️2d','🧊️3d'))
two='semio-s-artifact-nest-2d = { path = "../✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/📦️packages/🦀️rust" }\n'
sub(H,two,two+two.replace('nest-2d','nest-3d').replace('◻️2d','🧊️3d'))
A=R+'/🗃️apps/🦀️.rs'
for kind in ['Editor','Viewer']:
    k=kind.lower()
    use=f'use semio_hub_nest_nest2d_{k}_app::{{Nest2d{kind}App, Nest2d{kind}Apps}};\n'
    sub(A,use,use+use.replace('nest2d','nest3d').replace('Nest2d','Nest3d'))
sub(A,'        Nest2dViewer(Nest2dViewerApps),\n','        Nest2dViewer(Nest2dViewerApps),\n        Nest3dEditor(Nest3dEditorApps),\n        Nest3dViewer(Nest3dViewerApps),\n')
sub(A,'//#endregion 🗃️Apps',''.join(f'''
impl From<Nest3d{k}App> for NestApps {{
    fn from(app: Nest3d{k}App) -> Self {{
        Self::Nest3d{k}(app.into())
    }}
}}
''' for k in ['Editor','Viewer']).lstrip('\n')+'//#endregion 🗃️Apps')
M=R+'/🗃️apps/📦️packages/🦀️rust/Cargo.toml'
for k in ['editor','viewer']:
    line=f'semio-hub-nest-nest2d-{k}-app = {{ workspace = true }}\n'
    sub(M,line,line+line.replace('nest2d','nest3d'))
P=R+'/📦️packages/🦀️rust/Cargo.toml'
for line in ['semio-hub-nest-nest2d-registration = { workspace = true }\n','semio-s-artifact-nest-2d = { workspace = true }\n']:
    sub(P,line,line+line.replace('nest2d','nest3d').replace('nest-2d','nest-3d'))
sub(P,'the independently packaged nest2d artifact','the independently packaged nest2d and nest3d artifacts')
L=R+'/🦀️.rs'
d='        .declare_artifact(semio_hub_nest_nest2d_registration::artifact());\n'
sub(L,d,'        .declare_artifact(semio_hub_nest_nest2d_registration::artifact())\n        .declare_artifact(semio_hub_nest_nest3d_registration::artifact());\n')
sub(L,'    semio_hub_nest_nest2d_registration::register_mutation_rosters(builder)\n','    let builder = semio_hub_nest_nest2d_registration::register_mutation_rosters(builder);\n    semio_hub_nest_nest3d_registration::register_mutation_rosters(builder)\n')
a='        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_nest_2d::artifact_kind().id })\n'
sub(L,a,a+a.replace('nest_2d','nest_3d'))
K=R+'/🧩️component/📦️packages/🦀️rust/Cargo.toml'
sub(K,'ports = { react = 6046, wgpu = 6146 }\n','''ports = { react = 6046, wgpu = 6146 }

[[package.metadata.semio.playground]]
variant = "nest3d"
compositionConfigPath = "✏️s/🧑‍💻dev/🧩️catalog/🧊️wgpu/🟦️.ts"
devContribution = "✏️s/🧑‍💻dev/🎭️variants/🪺️nest/🧬️schema/🔣️.json"
app = "s.nest.nest3d@1/*#editor"
aliases = ["nest 3d"]
ports = { react = 6047, wgpu = 6147 }
''')
J='.claude/launch.json'
t=open(J,encoding='utf-8').read()
if 'nest-nest3d-react' not in t:
    i=t.index('    {\n      "name": "nest-nest2d-react"'); j=t.index('\n    },\n',i)+len('\n    },\n')
    b=t[i:j].replace('nest2d','nest3d').replace('6046','6047')
    open(J,'w',encoding='utf-8').write(t[:j]+b+t[j:])
for p,pre in [('✏️s/package.json','🔌️plugins/'),('🌎️hub/package.json','../✏️s/🔌️plugins/'),('🏢️semio-tech/package.json','../✏️s/🔌️plugins/'),('♻️mit-bestand/package.json','../✏️s/🔌️plugins/')]:
    two=f'"{pre}🪺️nest/🗿️artifacts/◻️2d/📦️packages/🟦️typescript"'
    sub(p,two,two+',\n    '+two.replace('◻️2d','🧊️3d'))
print('wired; now run: repo dependencies lock --all')
