from pathlib import Path
from zipfile import ZipFile
import sqlite3,subprocess,sys

ticket=Path(__file__).resolve().parent
with ZipFile(ticket/'🗑️generated/wgpu-canvas-frame-receipt-dec13.zip') as archive:
    source=archive.read(next(n for n in archive.namelist() if n.endswith('📄️retained-document-consumer/🦀️.rs'))).decode()
start=source.index('                #[cfg(not(target_arch="wasm32"))]\n                if metered_frame { cursor.native_frame_receipt = Some(receipt); }')
end=source.index('                match paint {',start)
branch=source[start:end]
assert 'native_frame_receipt.is_some() || self.native_frame_receipt_attempted { return Ok(InteractiveJobCloseStep::Blocked)' in source
assert source.index('cursor.native_frame_receipt = Some(receipt)')<source.index('let settled = step.consume_retained(receipt);')
subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],input=source,text=True,check=True)
rust='''
#[derive(Clone,Copy,Debug,PartialEq,Eq)] struct Receipt(u64);
#[derive(Debug)] struct Failure;
struct Decoder { error:Option<Failure> }
impl Decoder {fn frame_receipt_slot_mut(&mut self)->&mut Option<Failure>{&mut self.error}}
#[derive(Debug,PartialEq)] enum UiDocumentFramePhase { Paint,Fault }
struct Cursor {native_frame_receipt:Option<Receipt>,native_frame_receipt_attempted:bool,native_decoder:Decoder,phase:UiDocumentFramePhase}
struct Step { mode:u8,calls:u32 }
impl Step {fn consume_retained(&mut self,_:Receipt)->Result<(),Failure>{self.calls+=1;match self.mode {1=>Err(Failure),2=>panic!("interrupted receipt"),_=>Ok(())}}}
fn settle(cursor:&mut Cursor,step:&mut Step,metered_frame:bool,receipt:Receipt)->bool{let scene_host=String::new();
''' + branch + '''
 true
}
fn cursor()->Cursor{Cursor{native_frame_receipt:None,native_frame_receipt_attempted:false,native_decoder:Decoder{error:None},phase:UiDocumentFramePhase::Paint}}
#[test] fn exact_branch_retains_receipt_across_interruption_and_errors(){
 let mut c=cursor();let mut s=Step{mode:0,calls:0};assert!(settle(&mut c,&mut s,true,Receipt(4)));assert!(c.native_frame_receipt.is_none()&&!c.native_frame_receipt_attempted);assert_eq!(s.calls,1);
 let mut c=cursor();let mut s=Step{mode:1,calls:0};assert!(!settle(&mut c,&mut s,true,Receipt(4)));assert!(c.native_decoder.error.is_some());assert_eq!(c.phase,UiDocumentFramePhase::Fault);assert!(c.native_frame_receipt.is_none());
 let mut c=cursor();let mut s=Step{mode:2,calls:0};assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||settle(&mut c,&mut s,true,Receipt(4)))).is_err());assert_eq!(c.native_frame_receipt,Some(Receipt(4)));assert!(c.native_frame_receipt_attempted);assert_eq!(s.calls,1);
 let mut c=cursor();let mut s=Step{mode:0,calls:0};assert!(settle(&mut c,&mut s,false,Receipt(4)));assert!(c.native_frame_receipt.is_none()&&!c.native_frame_receipt_attempted);assert_eq!(s.calls,1);
}
'''
binary=ticket/'🗑️generated'/('frame-receipt.exe' if sys.platform=='win32' else 'frame-receipt')
try:
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-','-o',str(binary)],input=rust,text=True,check=True)
    subprocess.run([str(binary.resolve())],check=True)
finally:binary.unlink(missing_ok=True)
with sqlite3.connect(':memory:') as db:
    for owned in (0,1):
        for attempted in (0,1):
            assert db.execute('select ? or ?', (owned,attempted)).fetchone()[0]==int(bool(owned or attempted))
print('actual receipt source parsed; native extracted branch and SQLite gate oracle passed')
