import pathlib,re,subprocess
root=pathlib.Path.cwd()
ticket=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END'
base=root/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin'
s=(base/'🗃️document/🗄️document-archive-load/🦀️.rs').read_text()
state=re.search(r'#\[derive\(Clone, Copy, Debug, PartialEq, Eq\)\]\npub enum ActiveDocumentArchiveLoadState \{.*?\n\}',s,re.S).group()
decision=re.search(r'#\[derive\(Clone, Copy, Debug, PartialEq, Eq\)\]\npub enum FolderArchiveCancelDecision.*?\n}\n',s,re.S).group()
app=(base/'🧵️instance/🔌️plugin-app-impl/🦀️.rs').read_text()
start=app.index('    fn cancel_paged_folder_archive_load(')
end=app.index('\n    fn begin_command_document_archive_load(',start)
method=app[start:end]
pre=r'''
extern crate self as semio_plugin_document_media;
mod protocol{pub mod channel{pub mod archive_ingress{pub mod folder_archive_load{#[derive(Debug,PartialEq,Eq)]pub enum FolderArchiveLoadReply{Pending,Refused,Closed}}}}}
#[derive(Clone,Copy,Default)]struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}
#[derive(Default)]struct RetirementDemand{copy_bytes:usize,depth:usize}
#[derive(Debug)]struct OriginalTurnFailure;
struct StepContext<'a>{_p:std::marker::PhantomData<&'a()>}impl StepContext<'_>{fn retained_grant(&self)->usize{1}}
enum PluginLifecycleStep{Progress(RetainedCloneProgress)}
fn original_lifecycle_step(cx:&mut StepContext<'_>,_:usize,_:RetirementDemand,f:impl FnOnce(&mut StepContext<'_>,usize)->Result<(PluginLifecycleStep,bool),OriginalTurnFailure>)->Result<(),OriginalTurnFailure>{let _=f(cx,1)?;Ok(())}
#[derive(Clone,Copy,PartialEq,Eq)]struct Op(u64);
#[derive(Clone,Copy)]struct Handle{operation:Op,generation:u64}
struct Load{replacement:Option<Handle>,folder_origin:bool,state:ActiveDocumentArchiveLoadState,terminal_target:Option<ActiveDocumentArchiveLoadState>}
struct Job{operation:Op,generation:u64,committed:bool}
struct Registry<T>{v:Option<T>}impl<T> Registry<T>{fn get(&self,op:u64)->Option<&T>{if op==9{self.v.as_ref()}else{None}}}
struct Ingest{document_archive_loads:Registry<Load>,store_replacement_jobs:Registry<Job>,requests:usize}
impl Ingest{fn request_document_archive_cancel(&mut self,op:u64)->bool{assert_eq!(op,9);self.requests+=1;self.document_archive_loads.v.as_mut().unwrap().terminal_target=Some(ActiveDocumentArchiveLoadState::Cancelled);true}}
struct App{ingest:Ingest,retired:usize}
impl App{
fn retire_abandoned_document_archive_load(&mut self,_:u64,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.retired+=1;Ok(self.retired>1)}
'''
post=r'''
}
fn app(origin:bool,state:ActiveDocumentArchiveLoadState,target:Option<ActiveDocumentArchiveLoadState>,committed:bool)->App{
let handle=Handle{operation:Op(9),generation:3};
App{ingest:Ingest{document_archive_loads:Registry{v:Some(Load{replacement:Some(handle),folder_origin:origin,state,terminal_target:target})},store_replacement_jobs:Registry{v:Some(Job{operation:Op(9),generation:3,committed})},requests:0},retired:0}
}
fn main(){
use protocol::channel::archive_ingress::folder_archive_load::FolderArchiveLoadReply as R;
use ActiveDocumentArchiveLoadState as S;
let mut cx=StepContext{_p:std::marker::PhantomData};
let mut a=app(false,S::Running,None,false);assert_eq!(a.cancel_paged_folder_archive_load(9,&mut cx).unwrap(),R::Refused);assert_eq!(a.ingest.requests,0);
let mut a=app(true,S::Running,None,true);assert_eq!(a.cancel_paged_folder_archive_load(9,&mut cx).unwrap(),R::Refused);assert_eq!(a.ingest.requests,0);
let mut a=app(true,S::Running,None,false);assert_eq!(a.cancel_paged_folder_archive_load(9,&mut cx).unwrap(),R::Pending);assert_eq!(a.ingest.requests,1);
assert_eq!(a.cancel_paged_folder_archive_load(9,&mut cx).unwrap(),R::Pending);assert_eq!(a.cancel_paged_folder_archive_load(9,&mut cx).unwrap(),R::Closed);assert_eq!(a.ingest.requests,1);
let mut a=app(true,S::Fault,None,false);assert_eq!(a.cancel_paged_folder_archive_load(9,&mut cx).unwrap(),R::Refused);assert_eq!(a.retired,0);
}
'''
rs=pre.replace('impl App{',state+'\n'+decision+'\nimpl App{')+method+post
out=ticket/'🗑️generated/28/folder-cancel';out.mkdir(parents=True,exist_ok=True)
rustc='/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
subprocess.run([rustc,'--edition=2021','-Awarnings','-','-o',str(out/'app')],input=rs,text=True,check=True,timeout=12)
subprocess.run([str(out/'app')],check=True,timeout=5)
print('actual app cancellation method rejects foreign/committed/fault, requests once and waits for retirement; app and lifecycle collaborators mocked')
