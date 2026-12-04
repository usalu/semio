extern crate self as semio_framework_job;
extern crate self as semio_framework_value;

#[derive(Clone, Copy, Default)]
pub struct RetainedCloneGrant {
    maximum_items: usize,
    maximum_copy_bytes: usize,
    maximum_release_bytes: usize,
    maximum_depth: usize,
}

#[derive(Clone, Copy, Default)]
pub struct RetainedCloneProgress {
    copied_items: usize,
    copied_bytes: usize,
    released_bytes: usize,
}

#[derive(Default)]
pub struct RetirementDemand { copy_bytes: usize, release_bytes: usize, depth: usize }

#[derive(Debug)]
pub struct ValueError;
pub enum ValueRefusalKind { DepthLimit }
impl ValueError { fn literal(_: ValueRefusalKind, _: &str) -> Self { Self } }
pub type OriginalTurnFailure = ValueError;
impl ValueError { fn debit_original(error: Self, _: &mut StepContext<'_>) -> Self { error } }

pub struct StepContext<'a> { grant: RetainedCloneGrant, totals: &'a mut RetainedCloneProgress }
impl StepContext<'_> { fn retained_grant(&self) -> RetainedCloneGrant { self.grant } }

pub enum InteractiveJobCloseStep {
    Complete { progress: RetainedCloneProgress },
    Pending { progress: RetainedCloneProgress },
    Blocked,
}

struct TestEnginePacket(bool);
impl TestEnginePacket {
    fn terminal_is_empty(&self) -> bool { !self.0 }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if cx.grant.maximum_items == 0 { return frame_receive_close(Ok(InteractiveJobCloseStep::Blocked), cx); }
        self.0 = false;
        frame_receive_close(frame_inline_progress(0), cx)
    }
}

const FRAME_ENGINE_PACKET_PAGE_SLOTS: usize = 16;
const FRAME_ENGINE_PACKET_PAGES: usize = 16;
type FrameEnginePacketPage = [Option<TestEnginePacket>; FRAME_ENGINE_PACKET_PAGE_SLOTS];
struct FrameEnginePackets { slots: [Option<Box<FrameEnginePacketPage>>; FRAME_ENGINE_PACKET_PAGES], len: usize }

impl FrameEnginePackets {
    @@PACKET_METHODS@@
}

struct AppFrameAfterChrome { engine_packets: Option<FrameEnginePackets> }
impl AppFrameAfterChrome {
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let grant = cx.retained_grant();
        @@AFTER_CHROME_PACKET_CLOSE@@
        Err(ValueError)
    }
}

fn frame_inline_gate(grant: RetainedCloneGrant, _: usize) -> Result<Option<InteractiveJobCloseStep>, ValueError> {
    Ok((grant.maximum_items == 0).then_some(InteractiveJobCloseStep::Blocked))
}
fn frame_inline_progress(_: usize) -> Result<InteractiveJobCloseStep, ValueError> {
    Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, ..Default::default() } })
}
fn frame_receive_close(step: Result<InteractiveJobCloseStep, ValueError>, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, ValueError> {
    let step = step?;
    if let InteractiveJobCloseStep::Pending { progress } | InteractiveJobCloseStep::Complete { progress } = &step {
        cx.totals.copied_items += progress.copied_items;
        cx.totals.copied_bytes += progress.copied_bytes;
        cx.totals.released_bytes += progress.released_bytes;
    }
    Ok(step)
}
fn frame_received_child(step: Result<InteractiveJobCloseStep, ValueError>, _: RetainedCloneGrant, _: bool) -> Result<InteractiveJobCloseStep, ValueError> { step }
fn frame_original_primitive_close(cx: &mut StepContext<'_>, demand: RetirementDemand, advance: impl FnOnce(RetainedCloneGrant) -> Result<InteractiveJobCloseStep, ValueError>) -> Result<InteractiveJobCloseStep, ValueError> {
    assert!(demand.depth <= cx.grant.maximum_depth);
    frame_receive_close(advance(cx.grant), cx)
}
