from pathlib import Path
from zipfile import ZipFile
import sqlite3,subprocess,sys

ticket=Path(__file__).resolve().parent
with ZipFile(ticket/'🗑️generated/wgpu-canvas-frame-same-source-close-dec13.zip') as archive:
    source=archive.read(next(n for n in archive.namelist() if n.endswith('📄️retained-document-consumer/🦀️.rs'))).decode()
start=source.index('            #[cfg(not(target_arch="wasm32"))]\n            let step = if self.native_decoder.is_admitted()')
end=source.index('            return match step {',start)
branch=source[start:end]
assert 'lend_same_source_decoder_turn' in branch
assert 'self.native_decoder.close_refusals_original_step(cx)' in source
subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],input=source,text=True,check=True)
rust='''
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)] struct RetainedCloneProgress{n:u64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] enum InteractiveJobCloseStep { Pending{progress:RetainedCloneProgress}, Complete{progress:RetainedCloneProgress} }
impl InteractiveJobCloseStep {fn progress(self)->RetainedCloneProgress{match self {Self::Pending{progress}|Self::Complete{progress}=>progress}}}
#[derive(Debug)] struct Failure;
struct Decoder;
struct Owner { decoder:Decoder, scope:Option<()>,receipt:Option<()>,inner:Option<Failure>,outer:Option<Failure>,producer:Option<Failure>,admitted:bool }
impl Owner {
 fn is_admitted(&self)->bool{self.admitted}
 fn has_refusals(&self)->bool{self.scope.is_some()||self.receipt.is_some()||self.inner.is_some()||self.outer.is_some()||self.producer.is_some()}
 fn turn_parts_mut(&mut self)->Option<(&mut Decoder,&mut Option<()>,&mut Option<()>,&mut Option<Failure>,&mut Option<Failure>,&mut Option<Failure>)>{if self.has_refusals(){None}else{Some((&mut self.decoder,&mut self.scope,&mut self.receipt,&mut self.inner,&mut self.outer,&mut self.producer))}}
}
struct Cx { source:u64,fail_after:bool }
impl Cx {
 fn retained_grant(&self)->u64{7}
 fn lend_same_source_decoder_turn<T:Copy>(&mut self,_:&mut Decoder,_:u64,_:&mut Option<()>,_:&mut Option<()>,f:impl FnOnce(&mut Cx)->Result<T,Failure>)->Result<(Result<T,Failure>,(),()),Failure>{let x=f(self);if self.fail_after{Err(Failure)}else{Ok((x,(),()))}}
}
struct Producer{calls:u64,source:u64}
impl Producer {fn close_original_step(&mut self,cx:&mut Cx)->Result<InteractiveJobCloseStep,Failure>{assert_eq!(cx.source,self.source);self.calls+=1;Ok(InteractiveJobCloseStep::Pending{progress:RetainedCloneProgress{n:1}})}}
struct Cursor{native_decoder:Owner,producer:Producer}
impl Cursor {
 fn step(&mut self,cx:&mut Cx)->Result<InteractiveJobCloseStep,Failure>{
 if self.native_decoder.has_refusals(){return Ok(InteractiveJobCloseStep::Pending{progress:Default::default()})}
 let producer=&mut self.producer;
''' + branch + '''
 Ok(step)
 }
}
#[test] fn exact_close_branch_retains_post_callback_failure(){let mut cursor=Cursor{native_decoder:Owner{decoder:Decoder,scope:None,receipt:None,inner:None,outer:None,producer:None,admitted:true},producer:Producer{calls:0,source:17}};let mut cx=Cx{source:17,fail_after:true};assert!(matches!(cursor.step(&mut cx).unwrap(),InteractiveJobCloseStep::Pending{..}));assert_eq!(cursor.producer.calls,1);assert!(cursor.native_decoder.inner.is_some());cursor.step(&mut cx).unwrap();assert_eq!(cursor.producer.calls,1);cursor.native_decoder.inner=None;cx.fail_after=false;cursor.step(&mut cx).unwrap();assert_eq!(cursor.producer.calls,2);}
'''
binary=ticket/'🗑️generated'/('frame-close.exe' if sys.platform=='win32' else 'frame-close')
try:
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-','-o',str(binary)],input=rust,text=True,check=True)
    subprocess.run([str(binary.resolve())],check=True)
finally:binary.unlink(missing_ok=True)
with sqlite3.connect(':memory:') as db:
    for pending in (0,1):
        for admitted in (0,1):
            expected='retire' if pending else ('borrow' if admitted else 'plain')
            assert db.execute("select case when ? then 'retire' when ? then 'borrow' else 'plain' end",(pending,admitted)).fetchone()[0]==expected
print('actual close source parsed; extracted branch and SQLite gate oracle passed')
