import pathlib,subprocess
root=pathlib.Path.cwd()
ticket=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END'
base=root/'🧰️framework/🛍️products/💻️os/🔨️modules'
wire=(base/'📡️spr/🧵️channel/📦️archive/🛬️ingress/📥️folder-load.rs').read_text()
source=(base/'🔌️plugin/⚛️reactor/🚪️lifetime/📥️folder-load.rs').read_text()
start=source.index('    pub fn turn(')
end=source.index('\n    pub fn cancel(',start)
method=source[start:end]
pre=r'''
mod protocol{
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct DocumentArchiveIngressSeal{pub bytes:usize,pub sha256:[u8;32]}
pub const DOCUMENT_ARCHIVE_INGRESS_PAGE_BYTES:usize=4096;
pub mod wire{
'''
after=r'''
}}
use protocol::wire::{FolderArchiveLoadAction as Action,FolderArchiveLoadKey,FolderArchiveLoadReply as Reply,FolderArchiveLoadRequest};
use protocol::DocumentArchiveIngressSeal;
use std::mem::size_of;
#[derive(Clone,Copy)]struct ActorInstanceLifetime{instance_id:u32,activation_generation:u64,guest_lifetime:u64}
#[derive(Default,Clone,Copy)]struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize,retained_capacity_bytes:usize,released_bytes:usize}
impl RetainedCloneProgress{fn fits(self,_:Grant)->bool{true}}
#[derive(Clone,Copy)]struct Grant{maximum_depth:usize}
#[derive(Debug)]struct ValueError;
impl ValueError{fn invariant(_:&str)->Self{Self}fn retained_progress(&self)->RetainedCloneProgress{Default::default()}}
type OriginalTurnFailure=ValueError;
struct Effect;
struct StepContext<'a>{_p:std::marker::PhantomData<&'a ()>}
impl StepContext<'_>{
fn should_yield(&self)->bool{false}fn fuel_remaining(&self)->u64{1000}fn retained_grant(&self)->Grant{Grant{maximum_depth:1}}
fn consume_retained(&mut self,_:RetainedCloneProgress)->Result<(),ValueError>{Ok(())}fn consume_fuel(&mut self,_:u64){}fn consume_work(&mut self,_:u64){}
fn with_original_effect<T>(&mut self,_:Grant,f:impl FnOnce(&mut StepContext,&mut Effect)->T)->Result<Option<(T,u64)>,ValueError>{let mut e=Effect;Ok(Some((f(self,&mut e),1)))}
}
#[derive(Default)]struct FolderDocumentIdentity;
impl FolderDocumentIdentity{fn from_label(_:&str,_:(u64,u64))->Option<Self>{Some(Self)}fn matches(&self,_:&str)->bool{true}fn matches_witness(&self,_:Option<(u64,u64)>)->bool{true}}
struct VerifiedDocumentArchiveParent;impl VerifiedDocumentArchiveParent{fn folder_identity_bound(&self)->bool{true}fn bind_folder_identity(&mut self,_:&FolderDocumentIdentity,_:&mut Effect)->Result<Option<RetainedCloneProgress>,ValueError>{Ok(Some(Default::default()))}}
struct Source;type PagedDocumentArchiveIngress=Source;struct Turn{result:Result<RetainedCloneProgress,ValueError>}
const LIMITS:()=();
impl Source{
fn new(_seal:DocumentArchiveIngressSeal,_:())->Result<Self,ValueError>{Ok(Self)}
fn step(&mut self,_:usize,_:&[u8],_:&mut Effect)->Turn{Turn{result:Ok(Default::default())}}fn accepted(&self)->usize{0}
fn ready(&self)->bool{false}fn finish(&mut self,_:&mut Effect)->Turn{Turn{result:Ok(Default::default())}}
fn take_verified(&mut self,_:&mut Effect)->Result<Option<(VerifiedDocumentArchiveParent,RetainedCloneProgress)>,ValueError>{Ok(None)}
}
struct Intake{key:FolderArchiveLoadKey,seal:DocumentArchiveIngressSeal,document:FolderDocumentIdentity,source:Source,verified:Option<VerifiedDocumentArchiveParent>,retirement:Option<()>,submitted:bool}
#[derive(Default)]struct MountedFolderArchiveLoad{intake:Option<Box<Intake>>}
fn funded(_:&StepContext,_:RetainedCloneProgress)->bool{true}
impl MountedFolderArchiveLoad{
'''
post=r'''
fn release(&mut self,_:&mut StepContext)->Result<bool,ValueError>{self.intake=None;Ok(true)}
fn cancel(&mut self,_:&mut StepContext)->Result<bool,ValueError>{self.intake=None;Ok(true)}
}
fn main(){
let live=ActorInstanceLifetime{instance_id:7,activation_generation:3,guest_lifetime:5};
let key=FolderArchiveLoadKey{instance:7,activation:3,lifetime:5,sequence:9};
let seal=DocumentArchiveIngressSeal{bytes:6,sha256:[0;32]};
let mut cx=StepContext{_p:std::marker::PhantomData};
let mut owner=MountedFolderArchiveLoad::default();let mut calls=0;
let r=owner.turn(live,FolderArchiveLoadRequest{key,action:Action::Cancel},true,Some((1,1)),|op,_,cancel,_|{calls+=1;assert!(cancel);assert_eq!(op,1u64<<62|9);Ok(Reply::Pending)},&mut cx).unwrap();
assert_eq!(r,Reply::Pending);assert_eq!(calls,1);
let wrong=FolderArchiveLoadKey{lifetime:6,..key};let r=owner.turn(live,FolderArchiveLoadRequest{key:wrong,action:Action::Cancel},true,Some((1,1)),|_,_,_,_|panic!("foreign callback"),&mut cx).unwrap();assert_eq!(r,Reply::Refused);
owner.intake=Some(Box::new(Intake{key,seal,document:FolderDocumentIdentity,source:Source,verified:None,retirement:None,submitted:true}));
let r=owner.turn(live,FolderArchiveLoadRequest{key,action:Action::Cancel},true,Some((1,1)),|_,_,cancel,_|{assert!(cancel);Ok(Reply::Refused)},&mut cx).unwrap();assert_eq!(r,Reply::Refused);assert!(owner.intake.is_some());
let r=owner.turn(live,FolderArchiveLoadRequest{key,action:Action::Cancel},true,Some((1,1)),|_,_,_,_|Ok(Reply::Pending),&mut cx).unwrap();assert_eq!(r,Reply::Pending);assert!(owner.intake.is_some());
let r=owner.turn(live,FolderArchiveLoadRequest{key,action:Action::Cancel},true,Some((1,1)),|_,_,_,_|Ok(Reply::Closed),&mut cx).unwrap();assert_eq!(r,Reply::Closed);assert!(owner.intake.is_none());
owner.intake=Some(Box::new(Intake{key,seal,document:FolderDocumentIdentity,source:Source,verified:None,retirement:None,submitted:false}));
let r=owner.turn(live,FolderArchiveLoadRequest{key,action:Action::Cancel},true,Some((1,1)),|_,_,_,_|panic!("pre-submit callback"),&mut cx).unwrap();assert_eq!(r,Reply::Closed);
}
'''
rs=pre+wire+after+method+post
out=ticket/'🗑️generated/28/folder-cancel';out.mkdir(parents=True,exist_ok=True)
rustc='/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
subprocess.run([rustc,'--edition=2021','-Awarnings','-','-o',str(out/'turn')],input=rs,text=True,check=True,timeout=12)
subprocess.run([str(out/'turn')],check=True,timeout=5)
print('actual folder turn routed exact submitted/absent cancel, refused foreign, retained pending/refused and closed only after recipient; collaborators mocked')
