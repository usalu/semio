"""🧪 Exercise actual source-bound capture drain selection with shaped owners."""
from pathlib import Path
import subprocess
import tempfile
source=next(Path("✏️s").rglob("candidate-close.rs")).read_text()
a=source.index("    pub fn capture_drain_selected(")
b=source.index("\n    /// 📏 Quotes the selected capture-only",a)
selected=source[a:b].replace("pub(super) ", "")
select_start=source.index("    fn candidate_close(")
select_end=source.index("    /// 🧭 Selects capture cursor",select_start)
candidate_close=source[select_start:select_end]

program=r'''
#[derive(Clone,Copy)] enum RetainedXmlChildrenClose { Begin, Cursor, Source, Output, Owner }
#[derive(Debug)] struct ValueError; fn fault()->ValueError{ValueError}
struct Receiver(bool); impl Receiver{fn terminal_is_empty(&self)->bool{self.0}}
struct Capture{stage:RetainedXmlChildrenClose,output:Option<Vec<u8>>} impl Capture{fn close_stage(&self)->RetainedXmlChildrenClose{self.stage}fn handback_ready(&self)->bool{matches!(self.stage,RetainedXmlChildrenClose::Output)&&self.output.is_some()}}
#[derive(Clone,Copy)] enum CandidateClose {
 Swap, Held, Returned, Retirement, SealInsertion, RetireInsertion, ReturnIndexed, ReleaseInsertion,
 CaptureFailure, Receiver, CaptureBegin, CaptureCursor, CaptureAlias, CaptureOutput, CaptureOwner,
 ReturnAllocation, Slot, CloseAlias, ReleaseAlias, Acceptance, Source, Complete,
}
enum WorksheetCandidateCloseStage {
 Swap, Held, Returned, Retirement, Insertion, Capture, Allocation, Slot, Alias, Acceptance, Source, Complete, Receiver, CaptureFailure,
}
struct Owner;
impl Owner{fn terminal_is_empty(&self)->bool{false}fn retirement_started(&self)->bool{false}fn edit_retired(&self)->bool{false}}
const DRAIN_BEGIN:u8=3; const DRAIN_CURSOR:u8=4; const DRAIN_ALIAS:u8=5;
struct Flight(u8);
impl Flight{fn route(&self)->Option<u8>{(self.0!=0).then_some(self.0)}}
struct WorksheetCandidateFrontier{capture_accepted:bool,receiver:Receiver,insertion:Option<Owner>,capture:Option<Capture>,capture_flight:Flight,alias:Option<Owner>}
impl WorksheetCandidateFrontier{
 SELECTED
 CANDIDATE_CLOSE
 fn close_stage(&self)->WorksheetCandidateCloseStage{WorksheetCandidateCloseStage::Capture}
 fn capture_drain_pending(&self)->bool{matches!(self.capture_flight.route(),Some(DRAIN_BEGIN|DRAIN_CURSOR|DRAIN_ALIAS))}
 fn commit_post_pending(&self)->bool{false}
}
fn main(){
 let mut x=WorksheetCandidateFrontier{capture_accepted:true,receiver:Receiver(true),insertion:None,capture:Some(Capture{stage:RetainedXmlChildrenClose::Begin,output:Some(vec![7,9])}),capture_flight:Flight(0),alias:None};
 assert!(matches!(x.candidate_close(),Ok(CandidateClose::CaptureBegin)));
 x.capture_flight=Flight(1);
 assert!(x.candidate_close().is_err());
 assert!(x.selected_candidate_close(true).is_err());
 x.capture_flight=Flight(DRAIN_BEGIN);
 assert!(x.candidate_close().is_err());
 assert!(matches!(x.selected_candidate_close(true),Ok(CandidateClose::CaptureBegin)));
 x.capture.as_mut().unwrap().stage=RetainedXmlChildrenClose::Cursor;
 assert!(matches!(x.selected_candidate_close(true),Ok(CandidateClose::CaptureBegin)));
 x.capture_flight=Flight(DRAIN_CURSOR);
 x.capture.as_mut().unwrap().stage=RetainedXmlChildrenClose::Source;
 assert!(matches!(x.selected_candidate_close(true),Ok(CandidateClose::CaptureCursor)));
 x.capture_flight=Flight(DRAIN_ALIAS);
 x.capture.as_mut().unwrap().stage=RetainedXmlChildrenClose::Output;
 assert!(matches!(x.selected_candidate_close(true),Ok(CandidateClose::CaptureAlias)));
 assert!(x.capture_drain_selected().unwrap());
 x.capture_flight=Flight(0);
 for stage in [RetainedXmlChildrenClose::Begin,RetainedXmlChildrenClose::Cursor,RetainedXmlChildrenClose::Source]{x.capture.as_mut().unwrap().stage=stage;assert!(x.capture_drain_selected().unwrap());assert_eq!(x.capture.as_ref().unwrap().output.as_ref().unwrap(),&vec![7,9]);}
 x.capture.as_mut().unwrap().stage=RetainedXmlChildrenClose::Output;assert!(!x.capture_drain_selected().unwrap());assert_eq!(x.capture.as_ref().unwrap().output.as_ref().unwrap(),&vec![7,9]);
 x.capture.as_mut().unwrap().output=None;assert!(x.capture_drain_selected().is_err());x.capture.as_mut().unwrap().stage=RetainedXmlChildrenClose::Owner;assert!(x.capture_drain_selected().is_err());
 x.capture_accepted=false;assert!(!x.capture_drain_selected().unwrap());
}
'''.replace("SELECTED",selected).replace("CANDIDATE_CLOSE",candidate_close)
with tempfile.TemporaryDirectory(dir=Path(__file__).parent/"🗑️generated") as d:
 p=Path(d)/"law.rs"; p.write_text(program); out=Path(d)/"law"
 subprocess.run(["rustc","--edition=2021",str(p),"-o",str(out)],check=True)
 subprocess.run([str(out)],check=True)
print("capture drain preserves output until cursor and source owners finish")
