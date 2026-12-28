"""✂️ Splits the empty state lanes out of `semio-plugin-decl-views` into `semio-plugin-decl-empty-state`: mounts, manifests and locks only.

Writes nothing without `--apply`."""
import os,re,sys
ROOT=os.getcwd()+'/'
PLUGIN='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin'
VIEW=PLUGIN+'/📜️declaration/👁️view'
NEW=VIEW+'/🫙️empty-state'
VIEWS,EMPTY='semio-plugin-decl-views','semio-plugin-decl-empty-state'
RETIREMENTS=[('presence_retirement','👥️presence'),('no_config_retirement','🎚️config/🚫️none'),('no_draft_retirement','📝️draft/🚫️none'),('transient_retirement','🫧️transient')]
NORMAL=['semio-framework','semio-framework-pack-json','semio-framework-diagnostic','semio-framework-dsl-record','semio-framework-dsl-record-derive','semio-framework-pack','semio-framework-schema-composition','semio-framework-value','semio-framework-value-derive','semio-os-kernel','semio-plugin-ownership','semio-plugin-store-lifecycle','semio-plugin-transient-publication','semio-ui-locale']
DEV=['semio-framework-test-fixtures']
files,created={},{}
def read(p): return files[p] if p in files else open(ROOT+p,encoding='utf-8').read()
def once(p,old,new):
    s=read(p); assert s.count(old)==1,(p,old[:80],s.count(old)); files[p]=s.replace(old,new)

lib=VIEW+'/🦀️.rs'
for name,path in RETIREMENTS:
    once(lib,f'#[doc(hidden)]\n#[path = "../../{path}/♻️retirement/🦀️.rs"]\npub mod {name};\n','')
names=re.search(r'mod empty_lanes;\npub use empty_lanes::\{(.*?)\};\n',read(lib),re.S).group(1)
once(lib,f'#[path = "🕳️empty-lanes/🦀️.rs"]\nmod empty_lanes;\npub use empty_lanes::{{{names}}};\n',
  f'#[doc(hidden)]\npub use semio_plugin_decl_empty_state::{{{", ".join(n for n,_ in RETIREMENTS)}}};\npub use semio_plugin_decl_empty_state::{{{names}}};\n')

created[NEW+'/🦀️.rs']=('//! 🫙️ The uninhabited config, draft, presence and transient lanes with their store owners and retirement, below the declaration views that re-export them.\n'
 'extern crate semio_os_kernel as protocol;\nextern crate semio_os_kernel as store;\n'
 'use pack::snapshot::ArtifactPack;\nuse semio_framework_value::{ValueError, retained_clone::RetainedCloneProgress};\nuse semio_ui_locale::LocalizedLabel;\n\n'
 +''.join(f'#[doc(hidden)]\n#[path = "../../../{path}/♻️retirement/🦀️.rs"]\npub mod {name};\n' for name,path in RETIREMENTS)+
 f'\n#[path = "../🕳️empty-lanes/🦀️.rs"]\nmod empty_lanes;\npub use empty_lanes::{{{names}}};\n')

M=VIEW+'/📦️packages/🦀️rust/Cargo.toml'
manifest=read(M)
normal_part,dev_part=manifest.split('[dev-dependencies]')
def dep(name,part):
    line=next(l for l in part.split('\n') if l.startswith(name+' ='))
    return line.replace('path = "../','path = "../../')
header=manifest.split('[features]')[0]
assert '[dependencies]' not in header
header=header.replace('workspace = "../../../../../../../../.."','workspace = "../../../../../../../../../.."').replace(VIEWS,EMPTY).replace('id = "plugin-decl-views"','id = "plugin-decl-empty-state"')
header=re.sub(r'description = ".*"','description = "The uninhabited config, draft, presence and transient lanes of the plugin SDK with their store owners"',header)
created[NEW+'/📦️packages/🦀️rust/Cargo.toml']=(header+'[dependencies]\n'+''.join(dep(n,normal_part)+'\n' for n in NORMAL)+'\n[dev-dependencies]\n'+''.join(dep(n,dev_part)+'\n' for n in DEV)+'serde_json = "1.0.140"\n')
once(M,'semio-plugin-decl-tool-contract = {','semio-plugin-decl-empty-state = { path = "../../🫙️empty-state/📦️packages/🦀️rust" }\nsemio-plugin-decl-tool-contract = {')
once('Cargo.toml',f'    "{VIEW}/staged-form/📦️packages/🦀️rust",\n',f'    "{VIEW}/staged-form/📦️packages/🦀️rust",\n    "{NEW}/📦️packages/🦀️rust",\n')

locks=[]
for base,dirs,found in os.walk(ROOT):
    dirs[:]=[d for d in dirs if d not in('target','node_modules','.cache','.git','🎫️tickets')]
    if 'Cargo.lock' in found: locks.append(os.path.relpath(base+'/Cargo.lock',ROOT))
def key(x): return x.split(' ')
def name(block):
    m=re.match(r'\[\[package\]\]\nname = "([^"]+)"',block); return m.group(1) if m else None
touched,skipped=0,[]
for l in locks:
    s=read(l)
    if f'name = "{VIEWS}"\n' not in s: continue
    blocks=s.rstrip('\n').split('\n\n')
    if any(name(b)==EMPTY for b in blocks): skipped.append((l,'already split')); continue
    i=next(k for k,b in enumerate(blocks) if name(b)==VIEWS)
    have=re.findall(r'^ "([^"]+)",$',blocks[i],re.M)
    spelled={x.split()[0]:x for x in have}
    wanted=NORMAL+(DEV+['serde_json'] if l=='Cargo.lock' else [])
    missing=[n for n in wanted if n not in spelled]
    if missing: skipped.append((l,'stale: views entry lacks '+', '.join(missing))); continue
    version=re.search(r'version = "([^"]+)"',blocks[i]).group(1)
    entry=f'[[package]]\nname = "{EMPTY}"\nversion = "{version}"\ndependencies = [\n'+''.join(f' "{x}",\n' for x in sorted({spelled[n] for n in wanted},key=key))+']'
    blocks[i]=blocks[i][:blocks[i].index('dependencies = [\n')]+'dependencies = [\n'+''.join(f' "{x}",\n' for x in sorted(have+[EMPTY],key=key))+']'
    at=next(k for k,b in enumerate(blocks) if name(b) and name(b)>EMPTY)
    blocks.insert(at,entry)
    files[l]='\n\n'.join(blocks)+'\n'; touched+=1

apply='--apply' in sys.argv
for p in created: assert not os.path.exists(ROOT+p),(p,'exists')
if apply:
    for p,s in created.items():
        os.makedirs(os.path.dirname(ROOT+p),exist_ok=True); open(ROOT+p,'x',encoding='utf-8').write(s)
    for p,s in files.items(): open(ROOT+p,'w',encoding='utf-8').write(s)
print('applied' if apply else 'dry run',len(files)-touched,'sources/manifests,',touched,'locks,',len(created),'new files')
for row in skipped: print('  skipped',*row)
