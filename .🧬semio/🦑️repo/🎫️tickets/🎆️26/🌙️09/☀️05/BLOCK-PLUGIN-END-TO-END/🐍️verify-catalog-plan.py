"""🧪️ Exercise the real portable plan collector with independent ZIP/base64 checks."""
from pathlib import Path
from tempfile import TemporaryDirectory
import base64, json, struct, subprocess, zipfile
from io import BytesIO
root = Path.cwd()
ticket = Path(__file__).parent
bundle = (root / '✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🎒️catalog-bundles/🦀️.rs').read_text()
plan = (root / '✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🎒️catalog-plan/🦀️.rs').read_text()
parser = (root / '🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🦀️.rs').read_text()
base64_src = (root / '🧰️framework/🔨️modules/🚪️io/🔤️base64/🦀️.rs').resolve()

def function(src, name):
    start = src.index(name)
    start = src.rfind('\n', 0, start) + 1
    depth = 0
    for i in range(src.index('{', start), len(src)):
        if src[i] == '{': depth += 1
        elif src[i] == '}':
            depth -= 1
            if depth == 0: return src[start:i+1] + '\n'
    raise ValueError(name)
constants = bundle[bundle.index('pub const PUZZLE3D_MANIFEST_BYTES'):bundle.index('pub struct CatalogBundle')]
functions = ''.join(function(bundle, name) for name in ['fn mesh_name(', 'fn member_index(', 'fn reference(', 'fn referenced_slot(', 'fn is_stored_url(', 'fn validate_unattached_url(', 'fn mesh_data_url(', 'fn validate_glb('])
parse_fn = function(parser, 'fn parse_byte_file_url(')
source = r'''
extern crate self as semio_framework_value;
extern crate self as semio_framework_pack_json;
extern crate self as semio_s_plugin_block_exchange;
use std::collections::BTreeMap;
#[derive(Clone, Debug, PartialEq)] pub enum Value { Text(String), Number(u64), Array(Vec<Value>), Object(BTreeMap<String,Value>) }
pub fn array(rows: Vec<Value>) -> Value { Value::Array(rows) }
pub fn object(items: Vec<(&str,Value)>) -> Value { Value::Object(items.into_iter().map(|(k,v)|(k.into(),v)).collect()) }
#[macro_export] macro_rules! json {
 ({"path":"catalog.json", "text":$v:expr}) => { crate::object(vec![("path",crate::Value::Text("catalog.json".into())),("text",crate::Value::Text($v))]) };
 ({"path":$p:expr, "reference":$v:expr}) => { crate::object(vec![("path",crate::Value::Text($p)),("reference",crate::Value::Text($v.into()))]) };
 ({"path":$p:expr, "base64":$v:expr}) => { crate::object(vec![("path",crate::Value::Text($p)),("base64",crate::Value::Text($v.into()))]) };
 ({"version":1, "revision":$r:expr, "entries":$v:expr}) => { crate::object(vec![("version",crate::Value::Number(1)),("revision",crate::Value::Text($r)),("entries",$v)]) };
}
''' + f'#[path = {json.dumps(str(base64_src),ensure_ascii=False)}] mod base64_codec;\n' + r'''
pub use base64_codec::{base64_standard_decode, base64_standard_encode_into};
#[derive(Debug)] pub struct ByteReference { root: [u8;32], byte_size:u64 }
const BYTE_FILE_URL_SCHEME: &str = "semio-blob:";
const BYTE_FILE_MAXIMUM_BYTES: u64 = 1024*1024*1024;
fn parse_address_text(s:&str)->Option<[u8;32]> {
 if s.len()!=64 || !s.bytes().all(|c|c.is_ascii_digit() || (b'a'..=b'f').contains(&c)) { None } else { Some([0;32]) }
}
''' + parse_fn + r'''
pub mod mesh_reference { pub fn byte_file_length(url:&str)->Option<u64> { crate::parse_byte_file_url(url).map(|r|r.byte_size) } }
mod catalog_bundle {
''' + constants + functions + '\n}\nmod catalog_plan {\n' + plan.split('\n',1)[1] + '\n}\n' + r'''
fn field<'a>(v:&'a Value,k:&str)->&'a Value { let Value::Object(m)=v else { panic!() }; &m[k] }
#[test] fn plans_exact_mixed_sources_and_refuses_bad_inputs() {
 let glb = b"glTF\x02\0\0\0\x18\0\0\0\x04\0\0\0JSON{}  ";
 let inline = catalog_bundle::mesh_data_url(glb).unwrap();
 let stored = format!("semio-blob:{}:24b", "a".repeat(64));
 let assets = catalog_plan::collect([None,Some(stored.as_str()),Some("https://example.test/a.glb"),Some(inline.as_str())]).unwrap();
 assert_eq!(assets.rows.iter().map(|a| a.ordinal).collect::<Vec<_>>(),[1,3]);
 let out = catalog_plan::finish("{}".into(),4096,assets,[0xab;32]).unwrap();
 assert_eq!(field(&out,"version"),&Value::Number(1));
 assert_eq!(field(&out,"revision"),&Value::Text("ab".repeat(32)));
 let diverse: [u8;32] = std::array::from_fn(|i| i as u8);
 let exact = catalog_plan::finish("{}".into(),4096,catalog_plan::collect([Some(stored.as_str())]).unwrap(),diverse).unwrap();
 assert_eq!(field(&exact,"revision"),&Value::Text("000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f".into()));
 let Value::Array(entries)=field(&out,"entries") else { panic!() };
 assert_eq!(field(&entries[0],"path"),&Value::Text("catalog.json".into()));
 assert_eq!(field(&entries[1],"path"),&Value::Text("meshes/1.glb".into()));
 assert_eq!(field(&entries[1],"reference"),&Value::Text(stored.clone()));
 assert_eq!(field(&entries[2],"path"),&Value::Text("meshes/3.glb".into()));
 assert_eq!(field(&entries[2],"base64"),&Value::Text(inline.strip_prefix(catalog_bundle::GLB_DATA_PREFIX).unwrap().into()));
 for invalid in ["semio-blob:bad:1b", "SEMIO-BLOB:bad:1b", "semio-catalog:meshes/1.glb"] {
  assert!(catalog_plan::collect([Some(invalid)]).is_err());
 }
 assert!(catalog_plan::collect([Some(inline.as_str())]).is_err());
 let reference = |size| format!("semio-blob:{}:{size}b", "a".repeat(64));
 let capacity = catalog_bundle::MAX_BYTES - 22 - 2 * 92 - 2 * ("meshes/0.glb".len() + "catalog.json".len()) - 2;
 for size in [LARGE_GLB_FIXTURE, capacity] {
  let large = reference(size);
  assert!(catalog_plan::finish("{}".into(),4096,catalog_plan::collect([Some(large.as_str())]).unwrap(),[0;32]).is_ok());
 }
 let overflow = reference(capacity + 1);
 assert!(catalog_plan::finish("{}".into(),4096,catalog_plan::collect([Some(overflow.as_str())]).unwrap(),[0;32]).is_err());
 let too_large = reference(catalog_bundle::MAX_BYTES + 1);
 assert!(catalog_plan::collect([Some(too_large.as_str())]).is_err());
 assert!(catalog_plan::collect([Some("data:model/gltf-binary;base64,AAAA"),Some(stored.as_str())]).is_err());
 assert!(catalog_plan::collect(std::iter::repeat_n(Some(stored.as_str()),33)).is_err());
 let large = format!("semio-blob:{}:750000b", "a".repeat(64));
 assert!(catalog_plan::finish("x".repeat(150000),256*1024,catalog_plan::collect(std::iter::repeat_n(Some(large.as_str()),4)).unwrap(),[0;32]).is_err());
}
'''
budget = json.loads((root / '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑\u200d🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🗜️retained-zip/🔣️.json').read_bytes())['storedBudget']
source = source.replace('LARGE_GLB_FIXTURE', str(budget['largeGlbBytes']))
generated = ticket / '🗑️generated'; generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix='catalog-plan-', dir=generated) as folder:
    work=Path(folder); (work/'test.rs').write_text(source)
    subprocess.run(['rustc','--edition=2024','-Awarnings','--test',str(work/'test.rs'),'-o',str(work/'test')],check=True)
    subprocess.run([str((work/'test').resolve())],check=True)
mesh=struct.pack('<4sII',b'glTF',2,24)+struct.pack('<I4s',4,b'JSON')+b'{}  '
assert base64.b64decode(base64.b64encode(mesh),validate=True)==mesh
out=BytesIO()
with zipfile.ZipFile(out,'w',compression=zipfile.ZIP_STORED) as z:
    z.writestr('catalog.json','{}');z.writestr('meshes/1.glb',mesh);z.writestr('meshes/3.glb',mesh)
assert len(out.getvalue()) == 22 + sum(76+2*len(n)+len(b) for n,b in [('catalog.json',b'{}'),('meshes/1.glb',mesh),('meshes/3.glb',mesh)])
print('Python ZIP and base64 confirm stored entry framing and exact bytes')

with TemporaryDirectory(prefix='browser-retained-catalog-', dir=generated) as folder:
    work = Path(folder)
    mesh_path = work / 'source.glb'
    plan_path = work / 'plan.json'
    zip_path = work / 'catalog.zip'
    fixture = json.loads(subprocess.check_output(
        ['bun', str(ticket / '🧪️pages-stored-mesh.ts'), '--fixture-only', str(mesh_path)], text=True))
    browser = ['bun', str(ticket / '🧪️browser-retained-catalog.ts')]
    reference = subprocess.check_output([*browser, '--reference', str(mesh_path)], text=True).strip()
    assert reference == fixture['reference']
    plan_path.write_text(json.dumps({
        'version': 1,
        'revision': 'b' * 64,
        'entries': [{'path': 'catalog.json', 'text': '{}'}, {'path': 'meshes/0.glb', 'reference': reference}],
    }))
    subprocess.run([*browser, str(plan_path), str(mesh_path), str(zip_path)], check=True)
    with zipfile.ZipFile(zip_path) as archive:
        assert archive.namelist() == ['catalog.json', 'meshes/0.glb']
        assert archive.read('catalog.json') == b'{}'
        assert archive.read('meshes/0.glb') == mesh_path.read_bytes()
        assert archive.testzip() is None
        assert archive.getinfo('meshes/0.glb').file_size == budget['largeGlbBytes']
    print(f"Python ZIP verified {fixture['vertexCount']} vertices and {fixture['meshBytes']} exact bytes from the browser retained reader")
