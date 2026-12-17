
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CanvasTypedLayerStatus { Running,Ready,Fault(CanvasLayerSequenceFault),Closed }
impl CanvasTypedLayerSequence {
 pub fn status(&self)->CanvasTypedLayerStatus {match self.phase {Phase::Ready=>CanvasTypedLayerStatus::Ready,Phase::Fault(f)=>CanvasTypedLayerStatus::Fault(f),Phase::Taken|Phase::Closed=>CanvasTypedLayerStatus::Closed,_=>CanvasTypedLayerStatus::Running}}
}
