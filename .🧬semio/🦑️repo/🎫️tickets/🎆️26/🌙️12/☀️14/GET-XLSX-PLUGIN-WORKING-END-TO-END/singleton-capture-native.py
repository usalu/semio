from pathlib import Path
import subprocess
base=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base')
s=(base/'✏️editor/🧮️reference-work/singleton.rs').read_text()
def block(marker):
 start=s.index(marker);i=s.index('{',start)+1;depth=1
 while depth:
  if s[i]=='{':depth+=1
  if s[i]=='}':depth-=1
  i+=1
 return s[start:i]
methods='\n'.join(block(x) for x in ['    fn current(', '    pub fn capture(', '    pub fn status('])
pre=r'''
use std::sync::Arc;
#[derive(Debug)]struct ValueError;impl ValueError{fn invariant(_:&str)->Self{Self}}
#[derive(Debug)]struct OriginalTurnFailure;impl From<ValueError> for OriginalTurnFailure{fn from(_:ValueError)->Self{Self}}
#[derive(Clone,Copy,PartialEq,Eq)]struct NumericPreviewIdentity(u64);
#[derive(Clone,Copy)]struct OriginalSourceBinding(u8);impl OriginalSourceBinding{fn matches(self,cx:&StepContext<'_>)->bool{self.0==cx.id}}
#[derive(Clone,Copy)]struct Coordinates(u8);impl Coordinates{fn range(&self)->u8{self.0}fn reference(&self)->u8{1}}
#[derive(Clone,Copy)]struct DetachedAnchorPlacement{coordinates:Coordinates}impl DetachedAnchorPlacement{fn coordinates(&self)->Coordinates{self.coordinates}}
struct XlsxSnapshot;struct OriginalWorksheetRead{snapshot:Arc<XlsxSnapshot>,lease:(usize,u16,u64)}impl OriginalWorksheetRead{fn lease(&self)->Option<(usize,u16,u64)>{Some(self.lease)}fn snapshot(&self)->&XlsxSnapshot{&self.snapshot}}
struct StepContext<'a>{id:u8,ready:bool,_l:std::marker::PhantomData<&'a()>}
struct NumericPreview{identity:NumericPreviewIdentity,coordinates:Coordinates}
impl NumericPreview{fn admission_identity(&self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,_:&StepContext<'_>)->Result<NumericPreviewIdentity,ValueError>{Ok(self.identity)}fn detached_placement_into(&self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,out:&mut Option<DetachedAnchorPlacement>,_:&mut bool,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if !cx.ready{return Ok(false)}*out=Some(DetachedAnchorPlacement{coordinates:self.coordinates});Ok(true)}}
#[derive(Clone,Copy)]struct NumericEvaluationStatus;struct DirectReferenceWork;impl DirectReferenceWork{fn authenticated_answer(&self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,_:&NumericPreview,_:&StepContext<'_>)->Result<NumericEvaluationStatus,ValueError>{Ok(NumericEvaluationStatus)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum SingletonStatus{Pending,Singleton,Multiple}
struct SingletonCapture{binding:OriginalSourceBinding,lease:(usize,u16,u64),snapshot:usize,preview:NumericPreviewIdentity,formula:(usize,usize),placement:Option<DetachedAnchorPlacement>,settled:bool}
impl SingletonCapture{
'''
test=r'''
}
#[test]fn capture_survives_move_and_refuses_substitution(){let owner=Arc::new(XlsxSnapshot);let read=OriginalWorksheetRead{snapshot:owner.clone(),lease:(1,2,3)};let mut cx=StepContext{id:1,ready:false,_l:std::marker::PhantomData};let mut c=SingletonCapture{binding:OriginalSourceBinding(1),lease:read.lease,snapshot:std::ptr::from_ref(read.snapshot()) as usize,preview:NumericPreviewIdentity(4),formula:(0,0),placement:None,settled:true};let work=DirectReferenceWork;let preview=Box::new(NumericPreview{identity:NumericPreviewIdentity(4),coordinates:Coordinates(1)});assert!(!c.capture(&work,&read,1,[0;32],&owner,&preview,&mut cx).unwrap());let moved=*preview;cx.ready=true;assert!(c.capture(&work,&read,1,[0;32],&owner,&moved,&mut cx).unwrap());assert_eq!(c.status(),SingletonStatus::Singleton);let replacement=NumericPreview{identity:NumericPreviewIdentity(5),coordinates:Coordinates(1)};assert!(c.capture(&work,&read,1,[0;32],&owner,&replacement,&mut cx).is_err());}
'''
out=Path(__file__).parent/'🗑️generated/singleton-capture-native'
r=subprocess.run(['rustc','--crate-name','singleton_capture','--edition','2021','--test','-','-o',str(out)],input=pre+methods+test,text=True,capture_output=True)
if r.returncode:print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],text=True,capture_output=True);print(r.stdout);print(r.stderr);raise SystemExit(r.returncode)
