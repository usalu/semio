import pathlib,subprocess
root=pathlib.Path.cwd()
ticket=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END'
wire=(root/'🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress/📥️folder-load.rs').read_text()
test=(root/'🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🧪️wgpu-local-folders/🦀️.rs').read_text()
start=test.index('fn folder_fixture_exchange(')
end=test.index('\n}',start)+2
function=test[start:end]
rs='''mod protocol { pub mod channel { pub mod archive_ingress {
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct DocumentArchiveIngressSeal { pub bytes: usize, pub sha256:[u8;32] }
pub const DOCUMENT_ARCHIVE_INGRESS_PAGE_BYTES:usize=4096;
pub mod folder_archive_load {
'''+wire+'''
}}}}
use protocol::channel::archive_ingress::folder_archive_load::FolderArchiveLoadKey;
const FOLDER_TEST_SCHEMA:&str="schema";
struct FolderFixture { instance:u32, expected:Vec<u8>, key:Option<FolderArchiveLoadKey>, offset:usize, phase:u8 }
static FOLDER_FIXTURE:std::sync::Mutex<Option<FolderFixture>>=std::sync::Mutex::new(None);
'''+function+'''
fn main(){
 use protocol::channel::archive_ingress::{DocumentArchiveIngressSeal,folder_archive_load::*};
 *FOLDER_FIXTURE.lock().unwrap()=Some(FolderFixture{instance:1,expected:Vec::new(),key:None,offset:0,phase:0});
 let key=FolderArchiveLoadKey{instance:1,activation:0,lifetime:0,sequence:1};
 let action=FolderArchiveLoadAction::BeginCopy{seal:DocumentArchiveIngressSeal{bytes:6,sha256:[0;32]},document:"donor",schema:"schema"};
 assert_eq!(folder_fixture_exchange(FolderArchiveLoadRequest{key,action}),Ok(FolderArchiveLoadReply::Refused));
 assert_eq!(FOLDER_FIXTURE.lock().unwrap().as_ref().unwrap().phase,0);
}
'''
out=ticket/'🗑️generated/28/folder-copy-fixture';out.mkdir(parents=True,exist_ok=True)
rustc='/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
subprocess.run([rustc,'--edition=2021','-Awarnings','-','-o',str(out/'check')],input=rs,text=True,check=True,timeout=12)
subprocess.run([str(out/'check')],check=True,timeout=5)
print('actual wire and WGPU fixture match compile; Copy is refused without fixture mutation')
