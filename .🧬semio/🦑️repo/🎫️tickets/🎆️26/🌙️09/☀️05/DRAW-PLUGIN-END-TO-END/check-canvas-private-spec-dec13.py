from pathlib import Path
from zipfile import ZipFile
import sqlite3, subprocess, sys

ticket = Path(__file__).resolve().parent
out = ticket / '🗑️generated'
with ZipFile(out / 'wgpu-canvas-private-spec-dec13.zip') as archive:
    def get(suffix): return archive.read(next(n for n in archive.namelist() if n.endswith(suffix))).decode()
    source = get('🍃️nodes/🧩️node-model/🦀️.rs')
    all_rust = [archive.read(n).decode() for n in archive.namelist() if n.endswith('.rs')]
assert '    spec: WidgetSpec,' in source and '    content_revision: u64,' in source
assert '    pub spec: WidgetSpec,' not in source and '    pub content_revision: u64,' not in source
start = source.index('    pub fn spec(&self) -> &WidgetSpec')
end = source.index('    pub const fn component_generation(', start)
methods = source[start:end]
with sqlite3.connect(':memory:') as db:
    assert db.execute('select length(?), length(?), ? = ?', ('old','new','old','new')).fetchone() == (3,3,0)
rust = '''#[derive(PartialEq,Debug)] struct WidgetSpec(&'static str);
mod retained { use super::WidgetSpec; pub struct Node {spec:WidgetSpec,content_revision:u64} impl Node {
 pub fn new()->Self{Self{spec:WidgetSpec("old"),content_revision:9}}
''' + methods + '''} }
#[test] fn same_length_source_cannot_match_prior_claim() {
 let mut node=retained::Node::new(); let claim=node.content_revision(); let before=node.spec().0;
 node.spec_mut_versioned().unwrap().0="new";
 assert_eq!(before.len(),node.spec().0.len());assert_ne!(before,node.spec().0);assert_ne!(claim,node.content_revision());
 let current=node.content_revision();assert_eq!(node.replace_spec_versioned(WidgetSpec("new")),Ok(false));assert_eq!(current,node.content_revision());
 assert_eq!(node.replace_spec_versioned(WidgetSpec("old")),Ok(true));assert_ne!(current,node.content_revision());
}
'''
binary = out / ('private-spec.exe' if sys.platform == 'win32' else 'private-spec')
try:
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-','-o',str(binary)], input=rust, text=True, check=True)
    subprocess.run([str(binary.resolve()), '--nocapture'], check=True)
    private_fail = rust + '\nfn forbidden(node: &mut retained::Node) { node.spec = WidgetSpec("bad"); node.content_revision = 0; }\n'
    result = subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-','-o',str(binary)], input=private_fail, text=True, capture_output=True)
    assert result.returncode != 0 and result.stderr.count('private field') >= 2, result.stderr
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'], input='\n'.join('mod input_'+str(i)+' {\n'+s+'\n}' for i,s in enumerate(all_rust)), text=True, check=True)
finally: binary.unlink(missing_ok=True)
print('SQLite', sqlite3.sqlite_version, 'confirmed equal-length different source bytes; direct private field access refused')
