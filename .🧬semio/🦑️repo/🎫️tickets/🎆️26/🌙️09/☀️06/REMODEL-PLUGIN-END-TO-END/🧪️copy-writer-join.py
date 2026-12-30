from pathlib import Path
import json,subprocess,tempfile,sqlite3
root=Path.cwd();ticket=next(Path('.🧬semio').rglob('REMODEL-PLUGIN-END-TO-END'));generated=ticket/'🗑️generated/28';generated.mkdir(parents=True,exist_ok=True)
base=root/'🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🗜️codec'
w=(base/'🧩️wire-combinators-and-writers/🦀️.rs').read_text();e=(base/'📤️command-encoder/🦀️.rs').read_text()
def extract(text,prefix):
 start=text.index(prefix);op=text.index('{',start+len(prefix));depth=0
 for end in range(op,len(text)):
  depth+=(text[end]=='{')-(text[end]=='}')
  if depth==0:return text[start:end+1]
 raise ValueError(prefix)
helper=extract(w,'fn command_field_fits(')
methods='\n'.join(extract(w,p) for p in ['    pub(in super::super) fn try_new(', '    pub(super) fn flush(', '    pub(super) fn write(', '    pub(super) fn byte(', '    pub(in super::super) fn varint(', '    pub(in super::super) fn bytes(', '    pub(in super::super) fn string(']).replace('pub(in super::super) ','').replace('pub(super) ','')
arm=extract(e,'        AppCommand::LoadDocumentArchive { seq, archive } | AppCommand::MergeDocumentArchive { seq, archive } | AppCommand::CopyDocumentArchive { seq, archive } =>')
preflight=extract(e,'    if let AppCommand::CopyDocumentArchive { seq, archive } = command')
fits=extract(e,'fn copy_archive_wire_fits(')
c=(base/'📚️archive-and-pack-codecs/🦀️.rs').read_text()
estimator='\n'.join(extract(c,p) for p in ['fn archive_member_labels(', 'fn archive_wire_size(', 'pub fn document_archive_encoded_len(', 'pub fn document_archive_encoded_len_for_parent('])
fixture=json.loads((ticket/'🧪️copy-writer-join.json').read_text());neutral=json.loads((base/'📤️command-encoder/🧪️copy-preflight.json').read_text());assert fixture['small']=={'pack':neutral['wire']['pack'],'wire':neutral['wire']['encoded']};limits=(root/'🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🦀️.rs').read_text();assert 'COMMAND_PAGE_MAXIMUM_BYTES: usize = 4_096' in limits
assert 'COMMAND_MAXIMUM_BYTES / COMMAND_PAGE_MAXIMUM_BYTES' in limits
trace=(root/'🧰️framework/🔨️modules/⏱️trace/🧮️memory/🦀️.rs').read_text();assert 'GUEST_HOST_ANSWER_CEILING_BYTES: usize = 8_388_608' in trace
m=neutral['member'];labels=m['labels'];wire=','.join(str(v) for v in m['encoded']);
member_test='let a=Arc::new(AtomicUsize::new(0));let member=Member{ordinal:'+str(m['ordinal'])+',reference:Ref{artifact_id:'+json.dumps(labels[0],ensure_ascii=False)+'.into(),artifact_kind:'+json.dumps(labels[1])+'.into(),standard:'+json.dumps(labels[2])+'.into(),subset:'+json.dumps(labels[3])+'.into()},owner:Owner{parent:Ref{artifact_id:'+json.dumps(labels[4])+'.into(),artifact_kind:'+json.dumps(labels[5])+'.into(),standard:'+json.dumps(labels[6])+'.into(),subset:'+json.dumps(labels[7])+'.into()},slot:'+json.dumps(labels[8])+'.into(),child_id:'+json.dumps(labels[9])+'.into()},envelope_pack:vec!'+str(m['envelope'])+'};let command=AppCommand::CopyDocumentArchive{seq:'+str(m['seq'])+',archive:Archive{parent_pack:Source{bytes:vec!'+str(m['pack'])+',reads:a.clone()},parent_spr:Source{bytes:vec!'+str(m['spr'])+',reads:a},members:vec![member]}};let writer=match encode(&command){Ok(w)=>w,Err(_)=>panic!("member refused")};assert_eq!(&writer.current[..writer.current_len],&['+wire+']);'
harness=r'''
#![allow(dead_code)]
use std::sync::atomic::{AtomicUsize,Ordering};use std::sync::Arc;
const COMMAND_PAGE_MAXIMUM_BYTES:usize=4096;const COMMAND_MAXIMUM_PAGES:usize=2048;const DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS:usize=1024;
static SPINE:AtomicUsize=AtomicUsize::new(0);static CREATED:AtomicUsize=AtomicUsize::new(0);static DROPPED:AtomicUsize=AtomicUsize::new(0);
mod semio_framework_diagnostic {
 #[derive(Debug)]pub struct Fault{pub code:FaultCode}#[derive(Debug)]pub struct FaultCode(pub &'static str);pub enum FaultOrigin{Framework}
 impl FaultCode{pub fn new(code:&'static str)->Self{Self(code)}}impl Fault{pub fn new(_:FaultOrigin,code:FaultCode,_:&str)->Self{Self{code}}}
}
mod semio_framework_value {
 pub trait ByteReadSource{fn byte_len(&self)->usize;fn read_bytes(&self,at:usize,out:&mut[u8])->usize;}
 impl ByteReadSource for [u8]{fn byte_len(&self)->usize{self.len()}fn read_bytes(&self,at:usize,out:&mut[u8])->usize{let n=out.len().min(self.len()-at);out[..n].copy_from_slice(&self[at..at+n]);n}}
}
struct FixedCommandPage{bytes:Box<[u8;4096]>,len:usize}
impl FixedCommandPage{fn try_from_array(bytes:[u8;4096],len:u32)->Result<Self,semio_framework_diagnostic::Fault>{CREATED.fetch_add(1,Ordering::SeqCst);Ok(Self{bytes:Box::new(bytes),len:len as usize})}}
impl Drop for FixedCommandPage{fn drop(&mut self){DROPPED.fetch_add(1,Ordering::SeqCst);}}
struct CommandPageSet{pages:Vec<FixedCommandPage>}
impl CommandPageSet{fn try_new(_:usize)->Result<Self,semio_framework_diagnostic::Fault>{SPINE.fetch_add(1,Ordering::SeqCst);Ok(Self{pages:Vec::new()})}fn try_push(&mut self,p:FixedCommandPage)->Result<(),(semio_framework_diagnostic::Fault,FixedCommandPage)>{self.pages.push(p);Ok(())}}
HELPER
struct CommandPageWriter{pages:CommandPageSet,current:[u8;4096],current_len:usize,bytes:usize}
impl CommandPageWriter{METHODS}
struct Source{bytes:Vec<u8>,reads:Arc<AtomicUsize>}
impl Source{fn len(&self)->usize{self.bytes.len()}}
impl semio_framework_value::ByteReadSource for Source{fn byte_len(&self)->usize{self.bytes.len()}fn read_bytes(&self,at:usize,out:&mut[u8])->usize{self.reads.fetch_add(1,Ordering::SeqCst);let n=out.len().min(self.bytes.len()-at);out[..n].copy_from_slice(&self.bytes[at..at+n]);n}}
struct Ref{artifact_id:String,artifact_kind:String,standard:String,subset:String}struct Owner{parent:Ref,slot:String,child_id:String}struct Member{ordinal:u32,reference:Ref,owner:Owner,envelope_pack:Vec<u8>}
impl semio_framework_value::ByteReadSource for Vec<u8>{fn byte_len(&self)->usize{self.len()}fn read_bytes(&self,at:usize,out:&mut[u8])->usize{self.as_slice().read_bytes(at,out)}}
struct Archive{parent_pack:Source,parent_spr:Source,members:Vec<Member>}
type DocumentArchivePack=Archive;type OwnedDocumentMemberPackEntry=Member;
mod protocol{pub struct ProtocolError;}
fn malformed(_:&str,_:u64,_:&str)->protocol::ProtocolError{protocol::ProtocolError}
const DOCUMENT_ARCHIVE_MAXIMUM_BYTES:usize=64*1024*1024;
ESTIMATOR
FITS
enum AppCommand{LoadDocumentArchive{seq:u64,archive:Archive},MergeDocumentArchive{seq:u64,archive:Archive},CopyDocumentArchive{seq:u64,archive:Archive}}
fn encode(command:&AppCommand)->Result<CommandPageWriter,semio_framework_diagnostic::Fault>{PREFLIGHT let mut out=CommandPageWriter::try_new()?;match command{ARM};Ok(out)}
fn run(pack:usize,spr:usize,expected_reads:usize,expected_pages:usize){
 SPINE.store(0,Ordering::SeqCst);CREATED.store(0,Ordering::SeqCst);DROPPED.store(0,Ordering::SeqCst);let a=Arc::new(AtomicUsize::new(0));let b=Arc::new(AtomicUsize::new(0));
 let command=AppCommand::CopyDocumentArchive{seq:1,archive:Archive{parent_pack:Source{bytes:vec![7;pack],reads:a.clone()},parent_spr:Source{bytes:vec![8;spr],reads:b.clone()},members:vec![]}};
 let pointer=match &command{AppCommand::CopyDocumentArchive{archive,..}=>archive.parent_pack.bytes.as_ptr(),_=>unreachable!()};let fault=match encode(&command){Err(e)=>e,Ok(_)=>panic!("should refuse")};assert_eq!(fault.code.0,"plugin.command-page-count");assert_eq!(SPINE.load(Ordering::SeqCst),0);assert_eq!(a.load(Ordering::SeqCst),expected_reads);assert_eq!(b.load(Ordering::SeqCst),0);assert_eq!(CREATED.load(Ordering::SeqCst),expected_pages);assert_eq!(DROPPED.load(Ordering::SeqCst),expected_pages);let AppCommand::CopyDocumentArchive{archive,..}=&command else{unreachable!()};assert_eq!(archive.parent_pack.bytes.as_ptr(),pointer);println!("pack={pack} spr={spr} reads={} pages={} dropped={}",a.load(Ordering::SeqCst),CREATED.load(Ordering::SeqCst),DROPPED.load(Ordering::SeqCst));
}
fn accepted(pack:usize,reads:usize,pages:usize,total:usize){
 SPINE.store(0,Ordering::SeqCst);CREATED.store(0,Ordering::SeqCst);DROPPED.store(0,Ordering::SeqCst);let a=Arc::new(AtomicUsize::new(0));let b=Arc::new(AtomicUsize::new(0));let command=AppCommand::CopyDocumentArchive{seq:1,archive:Archive{parent_pack:Source{bytes:vec![7;pack],reads:a.clone()},parent_spr:Source{bytes:vec![],reads:b},members:vec![]}};let writer=match encode(&command){Ok(w)=>w,Err(_)=>panic!("boundary refused")};assert_eq!(SPINE.load(Ordering::SeqCst),1);assert_eq!(writer.bytes,total);assert_eq!(writer.pages.pages.len(),pages);assert_eq!(a.load(Ordering::SeqCst),reads);println!("accepted_bytes={} reads={} pages_before_finish={}",writer.bytes,reads,pages);
}
fn small(){let a=Arc::new(AtomicUsize::new(0));let command=AppCommand::CopyDocumentArchive{seq:1,archive:Archive{parent_pack:Source{bytes:vec![0,127,255],reads:a.clone()},parent_spr:Source{bytes:vec![],reads:a},members:vec![]}};let writer=match encode(&command){Ok(w)=>w,Err(_)=>panic!("small refused")};assert!(writer.pages.pages.is_empty());assert_eq!(&writer.current[..writer.current_len],&[52,1,3,0,127,255,0,0]);}
fn noncopy(){
 SPINE.store(0,Ordering::SeqCst);CREATED.store(0,Ordering::SeqCst);DROPPED.store(0,Ordering::SeqCst);let a=Arc::new(AtomicUsize::new(0));let b=Arc::new(AtomicUsize::new(0));let command=AppCommand::MergeDocumentArchive{seq:1,archive:Archive{parent_pack:Source{bytes:vec![7;4194304],reads:a.clone()},parent_spr:Source{bytes:vec![8;4194304],reads:b.clone()},members:vec![]}};assert!(encode(&command).is_err());assert_eq!(SPINE.load(Ordering::SeqCst),1);assert_eq!(a.load(Ordering::SeqCst),16384);assert_eq!(b.load(Ordering::SeqCst),0);assert_eq!(CREATED.load(Ordering::SeqCst),1024);assert_eq!(DROPPED.load(Ordering::SeqCst),1024);
}
fn member(){__MEMBER_TEST__}
fn empty_ref()->Ref{Ref{artifact_id:String::new(),artifact_kind:String::new(),standard:String::new(),subset:String::new()}}
fn many_members(){SPINE.store(0,Ordering::SeqCst);let reads=Arc::new(AtomicUsize::new(0));let members=(0..1025).map(|_|Member{ordinal:0,reference:empty_ref(),owner:Owner{parent:empty_ref(),slot:String::new(),child_id:String::new()},envelope_pack:vec![]}).collect();let command=AppCommand::CopyDocumentArchive{seq:1,archive:Archive{parent_pack:Source{bytes:vec![],reads:reads.clone()},parent_spr:Source{bytes:vec![],reads:reads.clone()},members}};let error=match encode(&command){Err(e)=>e,Ok(_)=>panic!("member overflow admitted")};assert_eq!(error.code.0,"plugin.document-archive-members");assert_eq!(SPINE.load(Ordering::SeqCst),0);assert_eq!(reads.load(Ordering::SeqCst),0);}
fn size_case(seq:u64,pack:usize,spr:usize,fits:bool){let a=Arc::new(AtomicUsize::new(0));let archive=Archive{parent_pack:Source{bytes:vec![0;pack],reads:a.clone()},parent_spr:Source{bytes:vec![0;spr],reads:a.clone()},members:vec![]};assert_eq!(copy_archive_wire_fits(seq,&archive),fits);assert_eq!(a.load(Ordering::SeqCst),0);}
fn main(){__JOIN_CASES__ ACCEPTED small();member();many_members();noncopy();__SIZE_VECTORS__}
'''.replace('HELPER',helper).replace('METHODS',methods).replace('ARM',arm).replace('PREFLIGHT',preflight).replace('ESTIMATOR',estimator).replace('FITS',fits).replace('__JOIN_CASES__',''.join(f"run({c['pack']},{c['spr']},{c['packReads']},{c['pages']});" for c in fixture['cases'])).replace('ACCEPTED',f"accepted({fixture['accepted']['pack']},{fixture['accepted']['packReads']},{fixture['accepted']['pagesBeforeFinish']},{fixture['accepted']['totalBytes']});").replace('__MEMBER_TEST__',member_test).replace('__SIZE_VECTORS__',''.join(f"size_case({c['seq']},{c['pack']},{c['spr']},{str(c['fits']).lower()});" for c in neutral['cases']))
with tempfile.TemporaryDirectory(dir=generated) as work:
 source=Path(work)/'join.rs';binary=Path(work)/'join';source.write_text(harness);rustc='/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc';subprocess.run([rustc,'--edition=2024',str(source),'-o',str(binary)],check=True,timeout=12);print(subprocess.run([str(binary)],check=True,capture_output=True,text=True,timeout=10).stdout)
db=sqlite3.connect(':memory:')
for case in fixture['cases']:
 assert db.execute('select ? / 256, ? / 4096',(case['pack'],case['pack'])).fetchone()==(case['pack']//256,case['pack']//4096)
print('SQLite arithmetic and live ceiling constants verified')
