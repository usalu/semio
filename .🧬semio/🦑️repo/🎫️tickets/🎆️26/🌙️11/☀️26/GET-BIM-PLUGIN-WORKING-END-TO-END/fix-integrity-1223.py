import pathlib,os,re,tomllib
B=pathlib.Path(os.path.expanduser('~/.frz/features1223-r1/✏️s/🔌️plugins/🏙️bim'))
M=B/'🗿️artifacts/🏢️model';A=M/'🏅️standards/🔖️1/🪆️subsets/✳️any'
def sub(p,old,new,count=1):
    t=p.read_text();assert t.count(old)>=1,(p,old);p.write_text(t.replace(old,new,count))
ws=M/'Cargo.toml'
missing={tomllib.loads(p.read_text())['package']['name']:p.parent for p in M.rglob('Cargo.toml') if p!=ws}
members=tomllib.loads(ws.read_text())['workspace']['members']
add=sorted(str(d.relative_to(M)) for d in missing.values() if str(d.relative_to(M)) not in members)
sub(ws,'members = [\n','members = [\n'+''.join(f'    "{a}",\n' for a in add))
sc=M/'📦️packages/🦀️rust/📜️script.ts'
listed=re.findall(r'"([^"]+)"',re.search(r'packages: \[(.*?)\]',sc.read_text()).group(1))
new=[n for n in missing if n not in listed]
sub(sc,'packages: [','packages: ['+''.join(f'"{n}", ' for n in sorted(new)))
def dep(crate,name,rel,after):
    p=crate/'Cargo.toml';t=p.read_text()
    i=t.index('\n[dependencies]\n')+len('\n[dependencies]\n')
    p.write_text(t[:i]+f'{name} = {{ path = "{rel}" }}\n'+t[i:])
for d,n,target in [(A/'✏️editor/🎮️commands/📤️export-model/📦️packages/🦀️rust','semio-s-artifact-bim-model-underlay-commands',A/'✏️editor/🎮️commands/🖇️underlays/📦️packages/🦀️rust'),
    (A/'🧬️schema/💡️inferences/🧱️core/📦️packages/🦀️rust','semio-s-artifact-bim-model-graph-plan',A/'🧬️schema/💡️inferences/🕸️model-graph/🧭️plan/📦️packages/🦀️rust')]:
    dep(d,n,os.path.relpath(target,d),None)
sub(A/'🚪️io/🔀️hubs/🦀️.rs','use semio_framework_pack::snapshot::ArtifactPack;','use pack::snapshot::ArtifactPack;')
for f,c in [('🚪️io/📤️export/🏗️ifc','terrain'),('✏️editor/🎮️commands/🪜️move-storey','georeference')]:
    p=A/f/'📦️packages/🦀️rust/Cargo.toml'
    t,k=re.subn(rf'(semio-s-artifact-bim-model-{c} = \{{ path = "[^"]+"), features = \["testkit"\]',r'\1',p.read_text());assert k==1;p.write_text(t)
print(add,sorted(new))
