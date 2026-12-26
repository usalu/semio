# 🧩️ The native Process 3D editor app of the hub names the editor's own member roster (Process3dMembers) instead of SemioMembers: source, crate dependency and hub lock: python3 apply-process-members.py [tree root, default .]
import os,re,sys
root=sys.argv[1] if len(sys.argv)>1 else '.'
app=os.path.join(root,'🌎️hub/🧩️compositions/🏭️process/🗃️apps/✏️process-editor')
host='semio-s-artifact-process-process3d-host'
writes={}
def edit(path,old,new):
    text=writes.get(path) or open(path,encoding='utf-8').read()
    if new in text: return
    assert text.count(old)==1,f'{path}: {text.count(old)} matches of {old[:80]!r}; apply by hand'
    writes[path]=text.replace(old,new)
source=os.path.join(app,'🦀️.rs')
edit(source,'use semio_s_artifact_stdio_semio::SemioMembers;\n','use semio_s_artifact_process_process3d_host::Process3dMembers;\n')
edit(source,'OriginalVcsApp<EditorApp<Process3dPlayApp>, SemioMembers>;','OriginalVcsApp<EditorApp<Process3dPlayApp>, Process3dMembers>;')
edit(os.path.join(app,'📦️packages/🦀️rust/Cargo.toml'),'semio-s-artifact-stdio-semio = { workspace = true }\n',host+' = { workspace = true }\n')
workspace=os.path.join(root,'🌎️hub/Cargo.toml')
text=open(workspace,encoding='utf-8').read()
if f'\n{host} = ' not in text:
    line=next(l for l in text.split('\n') if l.startswith('semio-s-artifact-process-process3d-editor = '))
    writes[workspace]=text.replace(line+'\n',line+'\n'+host+' = { path = "../✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🔨️modules/🏠️host/🧰️owned/📦️packages/🦀️rust" }\n',1)
lock=os.path.join(root,'🌎️hub/Cargo.lock')
text=open(lock,encoding='utf-8').read()
blocks=text.split('[[package]]')
at=next(i for i,b in enumerate(blocks) if b.startswith('\nname = "semio-hub-process-editor-app"\n'))
assert any(b.startswith(f'\nname = "{host}"\n') for b in blocks),f'{lock}: {host} is not locked yet; let cargo update the lock'
found=re.search(r'dependencies = \[\n(.*?)\]',blocks[at],re.S)
names=[l.strip().strip(',').strip('"') for l in found[1].split('\n') if l.strip()]
wanted=sorted(set(names)-{'semio-s-artifact-stdio-semio'}|{host})
if wanted!=names:
    blocks[at]=blocks[at][:found.start(1)]+''.join(f' "{n}",\n' for n in wanted)+blocks[at][found.end(1):]
    writes[lock]='[[package]]'.join(blocks)
for path,text in writes.items():
    open(path+'.next','w',encoding='utf-8').write(text); os.replace(path+'.next',path); print('wrote',path)
if not writes: print('already applied')
