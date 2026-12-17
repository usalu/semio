"""🔬 Compile the staged worksheet worker with deterministic packet and array fixtures."""
import pathlib
import sys

ticket = pathlib.Path(sys.argv[1])
generated = ticket / "🗑️generated"
out = generated / "paste-array-preparation"
source = (generated / "paste-worksheet-work/fixture.rs").read_text()


def edit(old, new):
    global source
    assert source.count(old) == 1, old
    source = source.replace(old, new)


edit("pub type OriginalTurnFailure = ValueError;", """#[derive(Debug)]
pub struct OriginalTurnFailure { work_refusal: Option<ValueError> }
impl From<ValueError> for OriginalTurnFailure {
    fn from(error: ValueError) -> Self { Self { work_refusal: Some(error) } }
}""")
start = source.index("impl ArtifactReservedSnapshotGuard")
end = source.index("#[derive(Clone, Copy, PartialEq, Eq, Debug)]\npub enum InteractiveJobCloseStep", start)
section = source[start:end].replace("Result<R, ValueError>", "Result<R, OriginalTurnFailure>").replace("Result<Option<R>, ValueError>", "Result<Option<R>, OriginalTurnFailure>").replace("return Err(ValueError);", "return Err(ValueError.into());")
source = source[:start] + section + source[end:]
edit("pub struct Packet { pub array: bool }", """pub struct Packet { pub array: bool, pub existing: bool, pub close_fault: bool }
    pub enum WorksheetGeometryStep { Ready, ArrayBlocked }
    impl Packet {
        pub fn prepare_worksheet_geometry(&mut self, _: usize, _: &mut RetainedAllocationEffect<'_>)
            -> RetainedWorkOutcome<(WorksheetGeometryStep, RetainedCloneProgress), ActionPacketFailure> {
            RetainedWorkOutcome {
                result: Ok((if self.array { WorksheetGeometryStep::ArrayBlocked } else { WorksheetGeometryStep::Ready }, Default::default())),
                work: 0,
            }
        }
    }
    impl ActionPacketFailure {
        pub fn retained_progress(&self) -> RetainedCloneProgress {
            match self { Self::Value(error) => error.retained_progress(), Self::Packet(failure) => failure.progress }
        }
    }""")
edit("pub source: &'a mut Option<()>,", "pub source: &'a mut Option<()>, pub depth: usize,")
source = source.replace("packet: &mut packet, source: &mut source }", "packet: &mut packet, source: &mut source, depth: 128 }")
edit("        pub(super) fn close(\n            &mut self, _: &mut action_packet::Packet,",
     """        pub(super) fn advance(
            &mut self, _: &mut action_packet::Packet, _: &OriginalReservedSnapshot<'_>, _: &lookup::discovery::Authority,
            effect: &mut RetainedAllocationEffect<'_>,
        ) -> RetainedWorkOutcome<RetainedCloneStep, action_packet::ActionPacketFailure> {
            let paid = effect.performed(1).unwrap();
            self.ready |= paid;
            RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(Default::default())), work: u128::from(paid) }
        }
        pub(super) fn close(
            &mut self, packet: &mut action_packet::Packet,""")
edit("            if effect.performed(1).unwrap() { self.closed = true; }",
     """            if effect.performed(1).unwrap() { self.closed = true; }
            if packet.close_fault {
                packet.close_fault = false;
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: 32, ..Default::default() };
                return RetainedWorkOutcome { result: Err(action_packet::ActionPacketFailure::Packet(action_packet::PacketFailure { progress })), work: 1 };
            }""")
a = source.index("mod worksheet_preparation {")
b = source.index('#[path = "worksheet-work.rs"]',a)
source = source[:a] + """#[path = "worksheet-preparation.rs"] mod worksheet_preparation;
mod streaming_array_work {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(super) enum ArrayStreamStep { Pending, Ordinary, GroupPlanning, Retired }
    #[derive(Default)]
    pub(super) struct StreamingArrayWork { pub decision: Option<ArrayStreamStep>, pub held: bool, pub stage: u8 }
    impl StreamingArrayWork {
        pub(super) fn decision(&self) -> Option<ArrayStreamStep> { self.decision }
        pub(super) fn can_return_owner(&self) -> bool { !self.held }
    }
}
mod streaming_array_turn {
    use super::*;
    use streaming_array_work::{ArrayStreamStep, StreamingArrayWork};
    pub(super) enum ArrayWorksheetGuard<'a> {
        Prepare(&'a mut ArtifactReservedSnapshotGuard),
        Retire(&'a ArtifactReservedSnapshotGuard),
    }
    pub(super) fn stream_worksheet_arrays<A: ArtifactApp<Snapshot = XlsxSnapshot>>(
        work: &mut StreamingArrayWork, _: &success::AdvanceHandoff, context: &mut advance_producer::AdvanceContext<'_, A>,
        _: &lookup::discovery::Authority, guard: ArrayWorksheetGuard<'_>, cx: &mut StepContext<'_>,
    ) -> Result<Option<Result<(ArrayStreamStep, RetainedCloneProgress), action_packet::ActionPacketFailure>>, OriginalTurnFailure> {
        match guard {
            ArrayWorksheetGuard::Prepare(_) => {
                if cx.retiring { return Err(ValueError.into()); }
                if work.stage == 0 {
                    work.held = true;
                    work.stage = 1;
                    return Ok(Some(Ok((ArrayStreamStep::Pending, Default::default()))));
                }
                let decision = if context.packet.as_ref().unwrap().existing { ArrayStreamStep::GroupPlanning } else { ArrayStreamStep::Ordinary };
                work.decision = Some(decision);
                work.held = false;
                Ok(Some(Ok((decision, Default::default()))))
            }
            ArrayWorksheetGuard::Retire(_) => {
                if !cx.retiring || !work.held { return Err(ValueError.into()); }
                work.held = false;
                Ok(Some(Ok((ArrayStreamStep::Retired, Default::default()))))
            }
        }
    }
}
""" + source[b:]
edit("extern crate self as semio_s_artifact_stdio_xlsx_base_model;", """extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xlsx_base_inferences;""")
edit("    pub mod snapshot { pub use crate::XlsxSnapshot; }",
     """    pub mod snapshot { pub use crate::XlsxSnapshot; }
    pub mod inferences { pub mod cell_address { pub use crate::lookup::discovery::Authority as XlsxWorksheetAuthority; } }""")
a = "pub mod success {\n    use super::*;"
edit(a, a + """
    pub fn prepare_native_worksheet_packet<A: ArtifactApp<Snapshot = XlsxSnapshot>, R>(
        _: &AdvanceHandoff, context: &mut advance_producer::AdvanceContext<'_, A>,
        guard: &mut ArtifactReservedSnapshotGuard, cx: &mut StepContext<'_>,
        visit: impl for<'a> FnOnce(OriginalReservedSnapshot<'a>, &mut action_packet::Packet, &mut RetainedAllocationEffect<'_>)
            -> RetainedWorkOutcome<(R, RetainedCloneProgress), action_packet::ActionPacketFailure>,
    ) -> Result<Option<Result<R, action_packet::ActionPacketFailure>>, OriginalTurnFailure> {
        let request = &*context.request;
        let packet = context.packet.as_mut().unwrap();
        guard.with_original_preparation(request, cx, move |original, cx| {
            let (turn, observed) = cx.with_original_source_effect((), |_, effect| visit(original, packet, effect))?.unwrap();
            assert_eq!(turn.work, observed);
            let progress = turn.result.as_ref().map_or_else(|error| error.retained_progress(), |(_, progress)| *progress);
            receive_original_retained_work(cx, RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(progress)), work: observed })?;
            Ok(turn.result.map(|(result, _)| result))
        })
    }
""")
edit('#[path = "ingress-transition.rs"]', '#[path = "../paste-worksheet-work/ingress-transition.rs"]')
edit("        for array in [false, true] {",
     "        for (array, existing, cancel_early) in [(false, false, false), (true, false, false), (false, true, false), (false, false, true)] {")
edit("let mut packet = Some(Packet { array });", "let mut packet = Some(Packet { array, existing, close_fault: !array && !existing && !cancel_early });")
edit("            for _ in 0..12 {\n                if let Some(step)", "            for iteration in 0..16 {\n                if let Some(step)")
edit("                if last != NativeWorksheetStep::Pending { break; }",
     "                if last != NativeWorksheetStep::Pending || cancel_early && iteration == 4 { break; }\n                assert!(work.index_mut().is_none());")
edit("            assert_eq!(last, if array { NativeWorksheetStep::ArrayReady } else { NativeWorksheetStep::Indexed });\n            assert_eq!(work.index_mut().is_some(), !array);",
     """            let expected = if array { NativeWorksheetStep::ArrayReady } else if existing { NativeWorksheetStep::ExistingArrays }
                else if cancel_early { NativeWorksheetStep::Pending } else { NativeWorksheetStep::Indexed };
            assert_eq!(last, expected);
            assert_eq!(work.index_mut().is_some(), expected == NativeWorksheetStep::Indexed);""")
edit("            let mut complete = false;", "            let mut complete = false;\n            let mut typed_close_error = false;")
edit("""                if matches!(work.close(handoff, &mut context, &guard, cx).unwrap(), InteractiveJobCloseStep::Complete { .. }) {
                    complete = true;
                    break;
                }""", """                let before = cx.copied;
                match work.close(handoff, &mut context, &guard, cx).unwrap() {
                    Ok(InteractiveJobCloseStep::Complete { .. }) => { complete = true; break; }
                    Ok(InteractiveJobCloseStep::Pending { .. }) => {}
                    Err(action_packet::ActionPacketFailure::Packet(failure)) => {
                        assert_eq!(cx.copied - before, failure.progress.copied_bytes);
                        typed_close_error = true;
                    }
                    Err(error) => panic!("unexpected close failure {error:?}"),
                }""")
edit("            assert!(complete && work.terminal_is_empty());",
     "            assert!(complete && work.terminal_is_empty());\n            assert_eq!(typed_close_error, expected == NativeWorksheetStep::Indexed);")

source = source.replace("-> Result<Option<Result<bool, action_packet::ActionPacketFailure>>, ValueError>", "-> Result<Option<Result<bool, action_packet::ActionPacketFailure>>, OriginalTurnFailure>")
source = source.replace("discovery: &mut WorksheetDiscoveryWork, _: WorksheetReadView<'_>, _: &mut StepContext<'_>) -> Result<bool, ValueError>",
                        "discovery: &mut WorksheetDiscoveryWork, _: WorksheetReadView<'_>, _: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure>")
source = source.replace("cx: &mut StepContext<'_>, outcome: RetainedWorkOutcome) -> Result<(), ValueError>",
                        "cx: &mut StepContext<'_>, outcome: RetainedWorkOutcome) -> Result<(), OriginalTurnFailure>")
(out / "fixture.rs").write_text(source)
