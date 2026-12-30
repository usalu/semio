"""🧪 Exercise actual native catalog picking, staging, and import chunk handoff."""
import os, json, struct, zipfile, shutil, subprocess
from pathlib import Path
from tempfile import TemporaryDirectory
root = Path.cwd()
ticket = Path(__file__).parent
native = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📂️shell-doc-open"
engine = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine"
stored = (native / "📦️native-stored-zip.rs").read_text()
glb = stored[stored.index("pub(super) struct GlbFrame"):stored.index("struct ZipSink")]
file_source = (engine / "🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/🦀️.rs").read_text()
def extract(start, end): return file_source[file_source.index(start):file_source.index(end, file_source.index(start))]
file_actions = extract("pub fn file_open_import_actions", "/// 🗣️ One document-transfer")
read_file = extract("pub fn read_picked_file", "/// 📤️ Opens the native file picker")
read_answer = extract("pub fn read_file_open_answer", "/// 📤️ Opens the browser file picker")
kernel = (root / "🧰️framework/🔨️modules/🎠️kernel/🎞️media-jobs/🦀️.rs").read_text()
chunks = kernel[kernel.index("pub const IMPORT_CHUNK_BYTES"):kernel.index("/// 🪪️ The shared pick identity")]
folder = root / "🧰️framework/🔨️modules/📁️filesystem/🫙️blob-folder/🦀️.rs"
source = r'''extern crate self as semio_framework;
extern crate self as semio_framework_blob_folder;
pub use semio_framework_value::DslValue;
#[path = "FOLDER"] mod folder;
pub use folder::guest_staging;
pub mod manifest {
    pub enum ArgSchema { String { options: Vec<OptionRow> }, Other }
    pub struct OptionRow { pub value: String }
}
struct Arg { id: String, schema: manifest::ArgSchema }
struct Command { id: String, args: Vec<Arg> }
struct Mode { commands: Vec<Command> }
struct App { commands: Vec<Command>, modes: Vec<Mode> }
struct Session { app: App }
struct DocumentState;
struct PluginState;
impl DocumentState { fn action_session_for_owner(&self, _: &ActionDescriptor, _: &PluginState, _: Option<(&String,u32)>) -> Option<Session> { None } }
#[derive(Clone)] struct ActionDescriptor { controller_id: String, action: String, args: Option<DslValue> }
struct OpenedFile { name: String, contents: String }
struct FileOpenRefusal { notice: &'static str, file: String, maximum_bytes: Option<u32> }
#[derive(Default)] struct FileOpenAnswer { opened: Vec<OpenedFile>, refusal: Option<FileOpenRefusal> }
struct PendingFileOpen { owner: (String,u32), controller_id: String, accept: String, read_as: Option<String>, import_action: String, args: Option<DslValue>, multiple: bool, max_file_bytes: Option<u32>, pick_guarded: bool }
struct PickedImport { owner: (String,u32), controller_id: String, import_action: String, opened: Vec<OpenedFile>, args: Option<DslValue>, multiple: bool, refusal: Option<FileOpenRefusal> }
mod staged_doc_open__theme_file_import_and_accessibility { pub async fn native_pick_paths(_: &str, _: bool) -> (Vec<std::path::PathBuf>,Vec<String>) { unreachable!() } }
fn debug_log(_: &str) {}
pub mod kernel { use semio_framework_value::DslValue; CHUNKS }
FILE_ACTIONS
READ_FILE
READ_ANSWER
mod native_stored_zip { FRAME }
#[path = "STAGING"] mod native_byte_staging;
#[path = "HELPER"] mod native_portable_catalog;
#[path = "PICKER"] mod native_catalog_picker;
'''
for key,value in {"FOLDER":folder,"FRAME":glb,"CHUNKS":chunks,"FILE_ACTIONS":file_actions,"READ_FILE":read_file,"READ_ANSWER":read_answer,"STAGING":native/"📥️native-byte-staging.rs","HELPER":native/"📥️native-portable-catalog.rs","PICKER":native/"📥️native-catalog-picker.rs"}.items(): source=source.replace(key,str(value))
source += r'''
#[test] fn mounted_catalog_and_legacy_import() {
    use semio_framework_replication_mutation::{ByteTreeReader, parse_byte_file_url, address_text};
    let request = || PendingFileOpen { owner:("puzzle".into(),7), controller_id:"puzzle".into(), accept:".zip".into(), read_as:Some("dataUrl".into()), import_action:"importSnapshot".into(), args:Some(DslValue::Object(vec![("pickSequence".into(),DslValue::String("7".into()))])), multiple:false, max_file_bytes:Some(3*1024*1024), pick_guarded:true };
    let path=std::env::var("BROWSER_CATALOG").unwrap();
    let expected_manifest=std::fs::read_to_string(std::env::var("CATALOG_MANIFEST").unwrap()).unwrap();
    let expected_mesh=std::fs::read(std::env::var("CATALOG_MESH").unwrap()).unwrap();
    let picked=native_catalog_picker::read_native_action_import(vec![path.into()],None,request(),Some("manifest"));
    assert!(picked.refusal.is_none()); assert_eq!(picked.opened.len(),1);
    let actions=file_open_import_actions(&picked.controller_id,&picked.import_action,picked.opened,picked.multiple,picked.args.as_ref());
    assert!(actions.len() > 1);
    let mut payload=String::new(); let mut reference=None;
    for (index, action) in actions.iter().enumerate() {
        let args=action.args.as_ref().unwrap();
        assert_eq!(args.get("chunk").and_then(DslValue::as_u64),Some(index as u64));
        assert_eq!(args.get("chunkCount").and_then(DslValue::as_u64),Some(actions.len() as u64));
        assert_eq!(args.get("fileCatalog").and_then(DslValue::as_str),Some("manifest"));
        assert_eq!(args.get("pickSequence").and_then(DslValue::as_str),Some("7"));
        let map:std::collections::BTreeMap<usize,String>=serde_json::from_str(args.get("fileCatalogAssets").and_then(DslValue::as_str).unwrap()).unwrap();
        if let Some(prior)=&reference { assert_eq!(prior,&map[&1]); } else { reference=Some(map[&1].clone()); }
        payload.push_str(args.get("payload").and_then(DslValue::as_str).unwrap());
    }
    assert_eq!(payload,expected_manifest);
    let reference=parse_byte_file_url(reference.as_deref().unwrap()).unwrap();
    let mut reader=ByteTreeReader::new(&reference).unwrap();
    while let Some(link)=reader.next() { reader.accept(&folder::guest_read(&address_text(&link.hash)).unwrap()).unwrap(); }
    assert_eq!(reader.into_bytes().unwrap(),expected_mesh);
    let path=std::env::var("LEGACY_FILE").unwrap();
    let picked=native_catalog_picker::read_native_action_import(vec![path.into()],None,request(),Some("manifest"));
    assert!(picked.refusal.is_none()); assert_eq!(picked.opened[0].contents,"data:application/octet-stream;base64,bGVnYWN5");
    assert!(picked.args.as_ref().unwrap().get("fileCatalog").is_none());
}
'''
build=Path("/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane/b/debug/build")
generated=ticket/"🗑️generated"; generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="native-picker-",dir=generated) as d:
    work=Path(d); libs=work/"libs"; libs.mkdir()
    for item in build.glob("*/*/out/*"):
        if item.suffix in {".rlib",".rmeta",".dylib",".so",".dll",".a"}:
            link=libs/item.name
            if not link.exists(): link.symlink_to(item)
    args=[]
    for name in ["semio-framework-deflate","semio-framework-pack-json","semio-framework-replication-mutation","semio-framework-value","semio-framework-trace","semio-framework-io-base64","semio-framework-hash","serde_json"]:
        crate=name.replace("-","_"); candidates=sorted((build/name).glob(f"*/*/lib{crate}-*.rlib"))
        item=next((x for x in reversed(candidates) if x.with_suffix(".rmeta").is_file()),None)
        assert item is not None, name
        args += ["--extern",f"{crate}={item}","--extern",f"{crate}={item.with_suffix('.rmeta')}"]
    manifest='{"schema":"manifest","padding":"'+"x"*70000+'","coordinate":-0.0,"objectKinds":[{"representations":[{"url":""},{"url":"semio-catalog:meshes/1.glb"}]}]}'
    size=1_440_388; mesh=b"glTF"+struct.pack("<III",2,size,size-20)+b"JSON"+b" "*(size-20)
    mp=work/"manifest.json"; mp.write_text(manifest); mesh_path=work/"mesh.glb"; mesh_path.write_bytes(mesh)
    browser=work/"model.puzzle-catalog.zip"; writer=root/"🧰️framework/🔨️modules/🗜️deflate/🎒️zip/🟦️.ts"
    js="import {readFileSync,writeFileSync} from 'node:fs'; import {writeZip} from "+json.dumps(writer.as_uri())+"; writeFileSync(process.argv[3],writeZip([{name:'catalog.json',bytes:readFileSync(process.argv[1])},{name:'meshes/1.glb',bytes:readFileSync(process.argv[2])}]));"
    subprocess.run(["node","--experimental-transform-types","--input-type=module","-e",js,str(mp),str(mesh_path),str(browser)],check=True)
    with zipfile.ZipFile(browser) as z: assert z.testzip() is None and z.read("meshes/1.glb")==mesh
    legacy=work/"legacy.txt"; legacy.write_text("legacy")
    source_path=work/"picker.rs"; source_path.write_text(source); binary=work/"picker"
    subprocess.run([shutil.which("rustc"),"--edition=2021","--test","-L",f"dependency={libs}",*args,str(source_path),"-o",str(binary)],check=True)
    env={**os.environ,"BROWSER_CATALOG":str(browser),"CATALOG_MANIFEST":str(mp),"CATALOG_MESH":str(mesh_path),"LEGACY_FILE":str(legacy),"S_DATA_DIR":str(work/"data")}
    subprocess.run([str(binary)],env=env,check=True)
print("Mounted native catalog and legacy file dispatch passed")
