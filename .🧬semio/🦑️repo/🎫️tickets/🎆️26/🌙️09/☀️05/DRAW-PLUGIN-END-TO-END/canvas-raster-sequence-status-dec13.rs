
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CanvasRasterSequenceStatus { Running,Ready,Fault(CanvasRasterSequenceFault),Closed }
impl CanvasRasterSourceSequence {
 pub fn status(&self)->CanvasRasterSequenceStatus {match self.phase {Phase::Ready=>CanvasRasterSequenceStatus::Ready,Phase::Fault(f)=>CanvasRasterSequenceStatus::Fault(f),Phase::Taken|Phase::Closed=>CanvasRasterSequenceStatus::Closed,_=>CanvasRasterSequenceStatus::Running}}
}
