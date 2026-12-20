//! ⚙️ One nonallocating retained XML traversal transition.

use super::frames::{Frame, FramePhase, NodeEvent, NodeKind};
use semio_framework_value::ValueError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Transition { Open, Empty, Leaf, NeedChild(usize), Close, Pop }

pub(crate) fn step(frame: &mut Frame, event: NodeEvent) -> Result<Transition, ValueError> {
    if frame.node != event.index { return Err(ValueError::invariant("XML traversal node changed")); }
    Ok(match frame.phase {
        FramePhase::Enter if event.kind == NodeKind::Element => {
            frame.next_child = event.first_child;
            if frame.next_child.is_some() {
                frame.phase = FramePhase::Children;
                Transition::Open
            } else {
                frame.phase = FramePhase::Exit;
                Transition::Empty
            }
        }
        FramePhase::Enter => {
            frame.phase = FramePhase::Exit;
            Transition::Leaf
        }
        FramePhase::Children => match frame.next_child {
            Some(child) => Transition::NeedChild(child),
            None => { frame.phase = FramePhase::Exit; Transition::Close }
        },
        FramePhase::Exit => Transition::Pop,
    })
}

pub(crate) fn accept_child(parent: &mut Frame, index: usize, event: NodeEvent) -> Result<Frame, ValueError> {
    if parent.phase != FramePhase::Children || parent.next_child != Some(index) || event.index != index {
        return Err(ValueError::invariant("XML traversal child changed"));
    }
    parent.next_child = event.next_sibling;
    Ok(Frame { node: index, next_child: None, phase: FramePhase::Enter })
}
