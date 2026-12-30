"""🧪 Compile and exercise the real native AP1 import function with real byte storage and mock shell services."""
import os
from pathlib import Path
import subprocess
import tempfile
root=Path.cwd();ticket=Path(__file__).parent;build=Path(os.environ["SEMIO_PORTABLE_RUST_BUILD"])
base=root / "🧰️framework/🛍️products/💻️os/🔨️modules"
opening=base / "📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/📂️open.rs"
receipt=base / "📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📂️shell-doc-open/📜️native-archive-roots.rs"
save=base / "📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/💾️save.rs"
sink=base / "📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/💾️save/📤️sink.rs"
portable=base / "📡️spr/🧵️channel/📦️archive/📦️portable/🦀️.rs"
blob=root / "🧰️framework/🔨️modules/📁️filesystem/🫙️blob-folder/🦀️.rs"
generated=ticket / "🗑️generated";generated.mkdir(exist_ok=True)
save_src=save.read_text();save_function=save_src[save_src.index("async fn save_portable_document("):];
s=opening.read_text();owned=s[s.index("pub struct NativeOpenedFile"):s.index("impl OpeningState {")];imp=s[s.index("async fn open_native_archive("):s.index("async fn open_native_file(")];selected=s[s.index("fn open_selected_file("):s.index("async fn read_selected_file(")];magic=s[s.index("fn is_portable_archive_magic("):s.index("#[cfg(test)]",s.index("fn is_portable_archive_magic("))]
with tempfile.TemporaryDirectory(dir=generated) as temporary:
 out=Path(temporary);deps=out/"deps";deps.mkdir()
 for a in build.glob("*/*/out/*"):
  if a.suffix in {".rlib",".rmeta",".dylib",".so",".dll",".a"}:
   t=deps/a.name
   if not t.exists():t.symlink_to(a)
 flags=[]
 for name in ("semio-framework-replication-mutation","semio-os-spr","semio-os-channel-archive","semio-framework-hash","semio-framework-async","serde_json"):
  alias=name.replace("-","_");libs=sorted((build/name).glob(f"*/*/lib{alias}-*.rlib"));lib=libs[0] if name=="semio-framework-replication-mutation" else libs[-1]
  flags.extend(["--extern",f"{alias}={lib}","--extern",f"{alias}={lib.with_suffix('.rmeta')}"])
 blob_source=blob.read_text().replace('#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]\nmod tests;',"")
 (out/"blob.rs").write_text(blob_source)
 port=portable.read_text().split('#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]',1)[0];(out/"portable.rs").write_text(port)
 (out/"sink.rs").write_text(sink.read_text().split("#[cfg(test)]",1)[0])
 rec=receipt.read_text().split("#[cfg(test)]",1)[0];(out/"receipt.rs").write_text(rec)
 support='''extern crate self as semio_framework;
pub mod manifest { #[derive(Clone)] pub enum ArgSchema { Number { max:Option<f64> }, Text } }
#[derive(Clone)] pub struct Arg {pub id:String,pub schema:manifest::ArgSchema}
#[derive(Clone)] pub struct Command {pub args:Vec<Arg>}
#[derive(Clone)] pub struct Mode {pub commands:Vec<Command>}
#[derive(Clone)] pub struct AppDefinition {pub id:String,pub io:Io,pub commands:Vec<Command>,pub modes:Vec<Mode>}
mod native_catalog_picker {pub(super) fn native_catalog_schema(args:&[crate::Arg])->Option<&str>{args.iter().find(|arg|arg.id=="fileCatalog").map(|_|"catalog")}}
extern crate self as semio_framework_blob_folder;
#[path="blob.rs"] mod blob;pub use blob::*;
pub use semio_os_channel_archive::archive_schema;
#[path="portable.rs"] pub mod portable;
mod protocol { pub mod os_spr { pub use semio_os_spr::*;pub use crate::portable; } pub use os_spr::{AppDocumentIdentity,DocumentArchivePack,encode_document_archive_bytes}; }
use std::{io::Read,path::{Path,PathBuf},sync::{Arc,atomic::{AtomicU8,AtomicU64,Ordering},OnceLock}};
use semio_framework_replication_mutation::ByteReference;
#[derive(Clone)] struct CancelToken; impl CancelToken {fn is_cancelled_now(&self)->bool{false}}
#[path="sink.rs"] mod sink;use sink::NativeDownloadSink;
#[derive(Debug,PartialEq,Eq)] enum NativeSaveOutcome{Cancelled,Delivered}
struct NativeMediaDeclaration;
#[derive(Clone)] pub struct Io {artifact_schema:String} #[derive(Clone)] struct Manifest {apps:Vec<AppDefinition>}
#[derive(Clone)] struct ProgramBridgeEntry{manifest:Manifest,roots:Vec<ByteReference>,deny_query:bool}
impl ProgramBridgeEntry{
 async fn create_app(&self,_:&str)->Result<u32,String>{Ok(7)}
 async fn read_app_document_archive(&self,_:u32)->Result<protocol::DocumentArchivePack,String>{Ok(protocol::DocumentArchivePack{parent_pack:vec![1],parent_spr:vec![2],members:vec![]})}
 fn destroy_app(&self,_:u32){}
 async fn load_app_document_archive(&self,_:u32,_:&protocol::DocumentArchivePack)->Result<(),String>{Ok(())}
 async fn read_app_document_identity(&self,_:u32)->Result<protocol::AppDocumentIdentity,String>{Ok(protocol::AppDocumentIdentity{app_instance_id:7,parent_document_id:Some("document".into()),base_revision:1})}
 async fn gateway_call(&self,_:u32,_:&str,_:&serde_json::Value,_:impl Fn()->bool+Clone+'static)->Result<serde_json::Value,(&'static str,String)>{assert!(!self.deny_query,"unsupported readDecodedState called");let lines:Vec<_>=self.roots.iter().map(|r|format!("{}:{}b",semio_framework_replication_mutation::address_text(&r.root),r.byte_size)).collect();Ok(serde_json::json!({"version":1,"kind":"state","state":{"version":1,"references":lines}}))}
}
#[path="receipt.rs"] mod native_archive_roots;
mod ui_host {use std::path::PathBuf;pub struct NativeFileDialogRequest;impl NativeFileDialogRequest{pub fn open<const N:usize>(_: [&str;N],_:bool)->Self{Self}} pub async fn select_native_paths(_:NativeFileDialogRequest)->Vec<PathBuf>{vec![]}}
static ROOT:OnceLock<[u8;32]>=OnceLock::new();
mod store_sync {pub mod sync {use std::path::{Path,PathBuf};pub struct FolderEventLogStorage(PathBuf);impl FolderEventLogStorage{
 pub fn new(path:PathBuf)->Self{Self(path)}
 pub async fn create_archive_if_absent(&self,_:&str,_:&str,bytes:&[u8])->Result<(),String>{let folder=crate::BlobFolder::in_folder(&self.0);if !self.0.ends_with("plain-document") && !matches!(folder.read(crate::ROOT.get().unwrap()),Ok(crate::BlobRead::Present(_))){return Err("missing before archive commit".into())}std::fs::write(self.0.join("committed"),bytes).map_err(|e|e.to_string())}
 pub fn archive_matches(&self,_:&str,bytes:&[u8],_:impl Fn()->bool)->Result<bool,String>{Ok(std::fs::read(self.0.join("committed")).map_err(|e|e.to_string())?==bytes)}
}}}
'''
 tests='''
#[test] fn actual_import_installs_tree_before_archive_commit_and_rejects_corruption(){
 use semio_framework_replication_mutation::ByteTreeWriter;use std::{collections::HashMap,future::Future,task::{Context,Poll,Wake,Waker}};
 struct Wakeup;impl Wake for Wakeup{fn wake(self:Arc<Self>) {}} fn run<F:Future>(f:F)->F::Output{let waker=Waker::from(Arc::new(Wakeup));let mut cx=Context::from_waker(&waker);let mut f=std::pin::pin!(f);loop{if let Poll::Ready(value)=f.as_mut().poll(&mut cx){return value}}}
 let dir=std::path::PathBuf::from(std::env::var_os("SEMIO_IMPORT_TEST_DIR").unwrap()).join(format!("semio-ap1-native-{}",std::process::id()));let _=std::fs::remove_dir_all(&dir);std::fs::create_dir_all(&dir).unwrap();
 let archive=protocol::DocumentArchivePack{parent_pack:vec![1],parent_spr:vec![2],members:vec![]};let canonical=semio_os_spr::encode_document_archive_bytes(&archive).unwrap();
 let mut pages=HashMap::new();let mut w=ByteTreeWriter::default();w.push(&vec![19;65553],&mut |h,b|{pages.insert(h,b);}).unwrap();let root=w.finish(&mut |h,b|{pages.insert(h,b);}).unwrap();ROOT.set(root.root).unwrap();
 let mut bytes=Vec::new();portable::write_portable_archive(&mut bytes,&canonical,&[root],&mut |h|Ok(pages.get(&h).cloned()),&||false,&mut |_,_|{}).unwrap();
 std::env::set_var("S_DATA_DIR", &dir);let staging=guest_staging().unwrap();for b in pages.values(){staging.write_content(b).unwrap();}
 let saved=dir.join("save.semio-archive");let owner=protocol::AppDocumentIdentity{app_instance_id:7,parent_document_id:Some("document".into()),base_revision:1};
 let save_program=ProgramBridgeEntry{manifest:Manifest{apps:vec![AppDefinition{id:"block".into(),io:Io{artifact_schema:"block".into()},commands:vec![Command{args:vec![Arg{id:"fileReferenceAbove".into(),schema:manifest::ArgSchema::Number{max:Some(1.0)}}]}],modes:vec![]}]},roots:vec![root],deny_query:false};
 assert_eq!(run(save_portable_document(save_program,"block".into(),owner,saved.clone(),CancelToken,Arc::new(AtomicU64::new(0)))).unwrap(),NativeSaveOutcome::Delivered);
 assert_eq!(std::fs::read(&saved).unwrap(),bytes);
 let input=dir.join("input.semio-archive");std::fs::write(&input,&bytes).unwrap();let dest=dir.join("document");std::fs::create_dir(&dest).unwrap();
 let program=ProgramBridgeEntry{manifest:Manifest{apps:vec![AppDefinition{id:"block".into(),io:Io{artifact_schema:"block".into()},commands:vec![Command{args:vec![Arg{id:"fileReferenceAbove".into(),schema:manifest::ArgSchema::Number{max:Some(1.0)}}]}],modes:vec![]}]},roots:vec![root],deny_query:false};
 let result=run(open_native_archive(program.clone(),"block".into(),4,dest.clone(),Some(input.clone()),CancelToken,Arc::new(AtomicU8::new(0)))).unwrap().unwrap();assert_eq!(result.document_id,"document");assert_eq!(std::fs::read(dest.join("committed")).unwrap(),canonical);
 let folder=BlobFolder::in_folder(&dest);for(h,b)in &pages{assert_eq!(folder.read(h).unwrap(),BlobRead::Present(b.clone()));}
 let corrupt=dir.join("bad.semio-archive");let mut bad=bytes;bad[16+canonical.len()+4]^=1;std::fs::write(&corrupt,bad).unwrap();let target=dir.join("bad-document");std::fs::create_dir(&target).unwrap();assert!(run(open_native_archive(program,"block".into(),4,target.clone(),Some(corrupt),CancelToken,Arc::new(AtomicU8::new(0)))).is_err());assert!(!target.join("committed").exists());
 let plain=ProgramBridgeEntry{manifest:Manifest{apps:vec![AppDefinition{id:"block".into(),io:Io{artifact_schema:"block".into()},commands:vec![],modes:vec![]}]},roots:vec![],deny_query:true};
 let owner=protocol::AppDocumentIdentity{app_instance_id:7,parent_document_id:Some("document".into()),base_revision:1};
 let plainfile=dir.join("plain.semio-archive");assert_eq!(run(save_portable_document(plain.clone(),"block".into(),owner,plainfile.clone(),CancelToken,Arc::new(AtomicU64::new(0)))).unwrap(),NativeSaveOutcome::Delivered);assert_eq!(std::fs::read(&plainfile).unwrap(),canonical);
 let plainfolder=dir.join("plain-document");std::fs::create_dir(&plainfolder).unwrap();assert!(run(open_native_archive(plain,"block".into(),4,plainfolder,Some(plainfile),CancelToken,Arc::new(AtomicU8::new(0)))).unwrap().is_some());
 let _=std::fs::remove_dir_all(dir);
}
'''
 file=out/"main.rs";file.write_text(support+owned+imp+selected+magic+save_function+tests);binary=out/"test"
 subprocess.run(["rustc","--edition=2021","--test","-Awarnings","-L",f"dependency={deps}",*flags,str(file),"-o",str(binary)],check=True);subprocess.run([str(binary)],check=True,env={**os.environ,"SEMIO_IMPORT_TEST_DIR":str(generated)})
