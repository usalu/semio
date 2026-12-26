import sys,shutil,pathlib
L,S=map(pathlib.Path,sys.argv[1:3])
def edit(rel,pairs):
    for side in 'ab':
        p=S/side/rel;p.parent.mkdir(parents=True,exist_ok=True);shutil.copy(L/rel,p)
    p=S/'b'/rel;t=p.read_text()
    for old,new in pairs:
        assert t.count(old)==1,(rel,old[:90],t.count(old));t=t.replace(old,new)
    p.write_text(t)
W='🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧵️operation-wire/'
t=(L/(W+'🦀️.rs')).read_text()
anchor=next(l for l in t.split('\n') if l.startswith('use ') and l.endswith(';'))
edit(W+'🦀️.rs',[(anchor+'\n',anchor+'\n/// 📄️ The most payload bytes one writer action moves from an operation into its output pages.\npub const ARTIFACT_OPERATION_FRAGMENT_BYTES:usize=1024;\n')] if t.count(anchor+'\n')==1 else [])
edit(W+'🧳️original/🦀️.rs',[('    pending:[u8;64],','    pending:[u8;super::ARTIFACT_OPERATION_FRAGMENT_BYTES],'),('pending:[0;64],','pending:[0;super::ARTIFACT_OPERATION_FRAGMENT_BYTES],')])
edit(W+'📤️edit/🦀️.rs',[('pending:[u8;64],length','pending:[u8;super::ARTIFACT_OPERATION_FRAGMENT_BYTES],length'),('pending:[0;64],','pending:[0;super::ARTIFACT_OPERATION_FRAGMENT_BYTES],')])
E='🧰️framework/🔨️modules/🎒️pack/🌱️value/🛫️encode/🫳️borrowed/⏳️cursor/🦀️.rs'
edit(E,[('                let count=output.len().min(maximum).min(length-frame.offset);\n','                let count=output.len().min(grant.maximum_copy_bytes).min(length-frame.offset);\n')])
