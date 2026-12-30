import json, pathlib, subprocess
root=pathlib.Path.cwd()
ticket=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END'
base=root/'🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress'
row=next(x for x in json.loads((base/'🧪️tests/🧫️fixtures/📬️folder-load-wire/🔣️.json').read_text())['requests'] if x['action']=='begin-copy')
wire=','.join(str(x) for x in bytes.fromhex(row['wireHex']))
sha=','.join(str(x) for x in bytes.fromhex(row['sha256']))
source=(base/'📥️folder-load.rs').read_text()
rs='''#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct DocumentArchiveIngressSeal { pub bytes: usize, pub sha256:[u8;32] }
pub const DOCUMENT_ARCHIVE_INGRESS_PAGE_BYTES:usize=4096;
mod wire {
'''+source.replace('//!','//!',1)+'''
}
fn main() {
 use wire::*;
 let key=FolderArchiveLoadKey{instance:7,activation:0,lifetime:0,sequence:1};
 let action=FolderArchiveLoadAction::BeginCopy { seal:DocumentArchiveIngressSeal {bytes:5000000,sha256:['''+sha+''']}, document:"donor-1",schema:"stdio.pdf.1.7" };
 let request=FolderArchiveLoadRequest{key,action};
 let expected=vec!['''+wire+'''];
 assert_eq!(request.encode().unwrap(),expected);
 assert_eq!(FolderArchiveLoadRequest::decode(&expected),Some(request));
 let mut invalid=expected.clone();invalid[12]=1;assert!(FolderArchiveLoadRequest::decode(&invalid).is_none());
 let mut out=Vec::with_capacity(FolderArchiveLoadReply::MAXIMUM_BYTES);
 assert!(FolderArchiveLoadReply::Admitted{activation:3,lifetime:5}.encode_into(request,&mut out));
 assert_eq!(FolderArchiveLoadReply::decode(request,&out),Some(FolderArchiveLoadReply::Admitted{activation:3,lifetime:5}));
}
'''
out=ticket/'🗑️generated/folder-copy-wire-hunk';out.mkdir(parents=True,exist_ok=True)
rustc='/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
subprocess.run([rustc,'--edition=2021','-Awarnings','-','-o',str(out/'check')],input=rs,text=True,check=True,timeout=12)
subprocess.run([str(out/'check')],check=True,timeout=5)
print('actual Rust wire module matches neutral copy request and reply; super seal and page constant mocked')
