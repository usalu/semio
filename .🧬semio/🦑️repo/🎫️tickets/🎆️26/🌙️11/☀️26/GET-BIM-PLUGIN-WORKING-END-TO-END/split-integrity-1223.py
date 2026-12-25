import pathlib,os,re,tomllib
M=pathlib.Path(os.path.expanduser('~/.frz/features1223-r1/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model'));A=M/'🏅️standards/🔖️1/🪆️subsets/✳️any';G=A/'✏️editor/🧵️gestures'
N='semio-s-artifact-bim-model-gestures-drafting';U=N.replace('-','_')
C=A/'✏️editor/📌️panels/🤝️coordination/📦️packages/🦀️rust';D=G/'🖋️drafting/📦️packages/🦀️rust'
def sub(p,old,new):
    t=p.read_text();assert old in t,(p,old);p.write_text(t.replace(old,new))
D.mkdir(parents=True)
files=[G/'🏔️site/🦀️.rs',G/'🏔️site/🧪️tests/🔬️unit/🦀️.rs',G/'📏️annotate/🖊️drafted/🦀️.rs']
src=''.join(f.read_text() for f in files)
used=set(re.findall(r'\b(semio_\w+|serde_json|serde)::',src))
man=(C/'Cargo.toml').read_text()
head=man[:man.index('[dependencies]')].replace('model-coordination"',f'model-gestures-drafting"').replace('crate of semio-s-artifact-bim-model: coordination','crate of semio-s-artifact-bim-model: gestures-drafting')
deps=man[man.index('[dependencies]'):man.index('[features]')].splitlines()
rel=lambda l:re.sub(r'path = "([^"]+)"',lambda m:f'path = "{os.path.relpath(os.path.normpath(C/m.group(1)),D)}"',l)
head=re.sub(r'workspace = "[^"]+"',f'workspace = "{os.path.relpath(M,D)}"',head)
keep,have=[],set()
for l in deps[1:]:
    m=re.match(r'([\w-]+?)(\.workspace)?\s*=',l)
    if m and m.group(1).replace('-','_') in used|{'semio_framework_value_derive'} and 'optional' not in l: keep.append(rel(l));have.add(m.group(1).replace('-','_'))
miss=used-have-{'serde_json','serde'}
assert not miss,miss
(D/'Cargo.toml').write_text(head+'[dependencies]\n'+'\n'.join(keep)+'\n\n[features]\ntestkit = []\n\n[dev-dependencies]\nserde_json.workspace = true\n')
def nest(mods,body):
    out='';
    for i,m in enumerate(mods): out+='    '*i+'#[path = "."]\n'+'    '*i+f'pub mod {m} {{\n'
    out+=''.join('    '*len(mods)+l+'\n' for l in body)
    for i in reversed(range(len(mods))): out+='    '*i+'}\n'
    return out
(D/'🦀️.rs').write_text('//! 🖋️ gestures-drafting of `semio-s-artifact-bim-model` — the site and detail drafting tools, a path-preserving carve of the artifact root mounts.\n\n'+nest(['editor','bim','gestures'],[
 '#[path = "../../../🏔️site/🦀️.rs"]','pub mod site;','#[path = "../../../📏️annotate/🖊️drafted/🦀️.rs"]','pub mod drafted;']))
R=C/'🪞️mirror/🦀️.rs'
t,k=re.subn(r'\n *#\[path = "[^"]*🏔️site/🦀️\.rs"\]\n *pub mod site;','',R.read_text());assert k==1;R.write_text(t)
t,k=re.subn(r'#\[path = "🖊️drafted/🦀️\.rs"\]\npub mod drafted;\n','',(G/'📏️annotate/🦀️.rs').read_text());assert k==1;(G/'📏️annotate/🦀️.rs').write_text(t)
c=f'semio_s_artifact_bim_model_coordination::editor::bim::gestures::'
p=G/'🦀️.rs';t=p.read_text().replace(c+'site::',U+'::editor::bim::gestures::site::').replace(c+'annotate::drafted::',U+'::editor::bim::gestures::drafted::');p.write_text(t)
gc=G/'📦️packages/🦀️rust/Cargo.toml'
sub(gc,'\n[dependencies]\n',f'\n[dependencies]\n{N} = {{ path = "{os.path.relpath(D,gc.parent)}" }}\n')
sub(M/'Cargo.toml','members = [\n',f'members = [\n    "{D.relative_to(M)}",\n')
sub(M/'📦️packages/🦀️rust/📜️script.ts','packages: [',f'packages: ["{N}", ')
MS=A/'✏️editor/🎮️commands/🪜️move-storey/📦️packages/🦀️rust/🪞️mirror/🦀️.rs'
t,k=re.subn(r'\n *#\[path = "\."\]\n *pub mod viewports \{\n *#\[cfg\(test\)\]\n *#\[path = "[^"]*"\]\n *pub mod tests;\n *\}','',MS.read_text());assert k==1;MS.write_text(t)
sub(G/'📦️packages/🦀️rust/🪞️mirror/🦀️.rs','            #[path = "."]\n            pub mod overlay {','            #[path = "."]\n            pub mod viewports {\n                #[cfg(test)]\n                #[path = "../../../🖼️viewports/🧪️tests/🔬️unit/🦀️.rs"]\n                pub mod tests;\n            }\n            #[path = "."]\n            pub mod overlay {')
print(keep and len(keep))
