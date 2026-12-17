"""🧩 Stage streaming array validation in reserved worksheet preparation."""
import pathlib
import sys

ticket = pathlib.Path(sys.argv[1])
generated = ticket / "🗑️generated"
source = generated / "paste-array-stream-join"
out = generated / "paste-array-preparation"
out.mkdir(exist_ok=True)


def edit(text, old, updated):
    assert text.count(old) == 1, old
    return text.replace(old, updated)


s = (source / "streaming-array-turn.rs").read_text()
a = "/// ⏭ Performs and settles one bounded array validation or retirement turn."
s = edit(s, a, """/// 🗝 Lends the appropriate original worksheet read for this job phase.
pub(super) enum ArrayWorksheetGuard<'a> {
    Prepare(&'a mut ArtifactReservedSnapshotGuard),
    Retire(&'a ArtifactReservedSnapshotGuard),
}

""" + a)
s = edit(s, "guard: &mut ArtifactReservedSnapshotGuard, cx: &mut StepContext<'_>,",
         "guard: ArrayWorksheetGuard<'_>, cx: &mut StepContext<'_>,")
s = edit(s, "    let closing = cx.original_retirement_active();", """    let closing = matches!(&guard, ArrayWorksheetGuard::Retire(_));
    if closing != cx.original_retirement_active() { return Err(invalid().into()); }""")
s = edit(s, """    if closing {
        guard.with_original_retirement_snapshot(request, cx, visit)
    } else {
        guard.with_original_preparation(request, cx, visit).map(Option::flatten)
    }""", """    match guard {
        ArrayWorksheetGuard::Prepare(guard) => guard.with_original_preparation(request, cx, visit).map(Option::flatten),
        ArrayWorksheetGuard::Retire(guard) => guard.with_original_retirement_snapshot(request, cx, visit),
    }""")
(out / "streaming-array-turn.rs").write_text(s)

s = (source / "streaming-array-work.rs").read_text()
a = "    pub(super) fn has_pending_settlement"
s = edit(s, a, """    /// 📭 Reports that only the paid fixed owner slot remains to be returned.
    pub(super) fn can_return_owner(&self) -> bool {
        !self.preview_open && self.growth.is_none() && self.pending.is_none()
            && self.cursor.release_demand().release_bytes == 0
    }

""" + a)
(out / "streaming-array-work.rs").write_text(s)

s = (generated / "worksheet-packet-preparation/worksheet-preparation.rs").read_text()
s = edit(s, "    ArrayBlocked,\n    Indexed,", "    ArrayBlocked,\n    GeometryReady,\n    Indexed,")
s = edit(s, "    index: &mut ActionWorksheetIndex,", "    mut index: Option<&mut ActionWorksheetIndex>,")
s = edit(s, "        if index.is_ready() {", "        if index.as_deref().is_some_and(ActionWorksheetIndex::is_ready) {")
s = edit(s, "                let turn = index.advance(packet, &original, authority, effect);", """                let Some(index) = index.as_deref_mut() else {
                    return RetainedWorkOutcome {
                        result: Ok((WorksheetPreparationStep::GeometryReady, RetainedCloneProgress::default())), work: 0,
                    };
                };
                let turn = index.advance(packet, &original, authority, effect);""")
(out / "worksheet-preparation.rs").write_text(s)

s = (generated / "occupied-edit-joined/worksheet-work.rs").read_text()
s = edit(s, "    worksheet_index_child::ActionWorksheetIndex,", """    streaming_array_turn::{ArrayWorksheetGuard, stream_worksheet_arrays},
    streaming_array_work::{ArrayStreamStep, StreamingArrayWork},
    worksheet_index_child::ActionWorksheetIndex,""")
s = edit(s, "Pending, ArrayReady, Indexed, Refused", "Pending, ArrayReady, ExistingArrays, Indexed, Refused")
s = edit(s, "    discovery: WorksheetDiscoveryWork,", "    discovery: WorksheetDiscoveryWork,\n    array_work: Option<StreamingArrayWork>,")
a = """        if self.index.is_none() {
            funded_slot(cx, size_of::<Option<ActionWorksheetIndex>>(), || self.index = Some(ActionWorksheetIndex::default()))?;
            return Ok(Some(Ok(NativeWorksheetStep::Pending)));
        }"""
s = edit(s, a, """        let Some(array_work) = self.array_work.as_mut() else {
            let geometry = advance_worksheet_preparation(None, handoff, context, authority, guard, cx)?;
            return match geometry {
                Some(Ok(WorksheetPreparationStep::GeometryReady)) => {
                    funded_slot(cx, size_of::<Option<StreamingArrayWork>>(), || self.array_work = Some(StreamingArrayWork::default()))?;
                    Ok(Some(Ok(NativeWorksheetStep::Pending)))
                }
                Some(Ok(WorksheetPreparationStep::ArrayBlocked)) => Ok(Some(Ok(NativeWorksheetStep::ArrayReady))),
                Some(Err(error)) => Ok(Some(Err(error))),
                _ => Ok(Some(Ok(NativeWorksheetStep::Pending))),
            };
        };
        match array_work.decision() {
            Some(ArrayStreamStep::Ordinary) => {}
            Some(ArrayStreamStep::GroupPlanning) => return Ok(Some(Ok(NativeWorksheetStep::ExistingArrays))),
            Some(_) => return Err(invalid().into()),
            None => {
                let step = stream_worksheet_arrays(array_work, handoff, context, authority, ArrayWorksheetGuard::Prepare(guard), cx)?;
                return Ok(step.map(|result| result.map(|(step, _)| match step {
                    ArrayStreamStep::GroupPlanning => NativeWorksheetStep::ExistingArrays,
                    _ => NativeWorksheetStep::Pending,
                })));
            }
        }
        if self.index.is_none() {
            funded_slot(cx, size_of::<Option<ActionWorksheetIndex>>(), || self.index = Some(ActionWorksheetIndex::default()))?;
            return Ok(Some(Ok(NativeWorksheetStep::Pending)));
        }""")
s = edit(s, "advance_worksheet_preparation(index, handoff", "advance_worksheet_preparation(Some(index), handoff")
s = edit(s, "                WorksheetPreparationStep::Pending => NativeWorksheetStep::Pending,",
         "                WorksheetPreparationStep::Pending | WorksheetPreparationStep::GeometryReady => NativeWorksheetStep::Pending,")
s = edit(s, """        self.index.as_mut().filter(|index| index.is_ready())""", """        if self.array_work.as_ref().and_then(StreamingArrayWork::decision) != Some(ArrayStreamStep::Ordinary) {
            return None;
        }
        self.index.as_mut().filter(|index| index.is_ready())
    }

    /// 🛡 Lends the exact scalar membership decision with the still-bound worksheet index.
    pub(super) fn scalar_array_work(&self) -> Option<&StreamingArrayWork> {
        self.array_work.as_ref().filter(|work| work.decision() == Some(ArrayStreamStep::Ordinary))""")
s = edit(s, "    ) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {",
         "    ) -> Result<Result<InteractiveJobCloseStep, ActionPacketFailure>, OriginalTurnFailure> {")
a = s.index("        let request = &*context.request;")
b = s.index("        if let Some(cursor) = self.cursor.as_mut()",a)
s = s[:a] + """        let request = &*context.request;
        if self.index.as_ref().is_some_and(ActionWorksheetIndex::terminal_is_empty) {
            let progress = funded_slot(cx, size_of::<Option<ActionWorksheetIndex>>(), || self.index = None)?;
            return Ok(Ok(InteractiveJobCloseStep::Pending { progress }));
        }
        if let Some(index) = self.index.as_mut() {
            return guard.with_original_retirement_snapshot(request, cx, |_, cx| {
                let packet = context.packet.as_mut().ok_or_else(invalid)?;
                let grant = cx.retained_grant();
                let Some((turn, observed)) = cx.with_original_source_effect(grant, |cx, effect| index.close(packet, cx, effect))?
                    else { return Ok(Ok(InteractiveJobCloseStep::Pending { progress: Default::default() })); };
                let progress = turn.result.as_ref().map_or_else(|error| error.retained_progress(), |step| step.progress());
                let settled = receive_original_retained_work(cx, RetainedWorkOutcome {
                    result: Ok(RetainedCloneStep::Progress(progress)), work: observed,
                });
                if observed != turn.work {
                    let refusal = invalid().with_retained_progress(progress);
                    return Err(match settled { Ok(_) => refusal.into(), Err(mut failure) => {
                        failure.work_refusal = Some(refusal); failure
                    } });
                }
                settled?;
                Ok(turn.result.map(|_| InteractiveJobCloseStep::Pending { progress }))
            });
        }
        if self.array_work.as_ref().is_some_and(StreamingArrayWork::can_return_owner) {
            let progress = funded_slot(cx, size_of::<Option<StreamingArrayWork>>(), || self.array_work = None)?;
            return Ok(Ok(InteractiveJobCloseStep::Pending { progress }));
        }
        if let Some(array_work) = self.array_work.as_mut() {
            let authority = guard.with_original_retirement_snapshot(request, cx, |original, cx| {
                let read = WorksheetReadView::reserved(&original)?;
                self.discovery.preview_input_borrowed(read, cx)?.as_ref().ok_or_else(invalid).map_err(Into::into)
            })?;
            let step = stream_worksheet_arrays(array_work, handoff, context, authority, ArrayWorksheetGuard::Retire(guard), cx)?;
            return Ok(match step {
                Some(result) => result.map(|(_, progress)| InteractiveJobCloseStep::Pending { progress }),
                None => Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }),
            });
        }
""" + s[b:]
s = edit(s, "return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() });",
         "return Ok(Ok(InteractiveJobCloseStep::Pending { progress: step.progress() }));")
present = "return Ok(InteractiveJobCloseStep::Pending { progress });"
assert s.count(present) == 2
s = s.replace(present, "return Ok(Ok(InteractiveJobCloseStep::Pending { progress }));")
s = edit(s, "        Ok(InteractiveJobCloseStep::Complete { progress: Default::default() })",
         "        Ok(Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }))")
s = edit(s, "self.index.is_none() && self.discovery.terminal_is_empty()",
         "self.index.is_none() && self.array_work.is_none() && self.discovery.terminal_is_empty()")
(out / "worksheet-work.rs").write_text(s)

s = (generated / "native-paste-host/preparation.rs").read_text()
a = "    ArrayReady,\n    NativeReady,"
s = edit(s, a, "    ArrayReady,\n    ExistingArrays,\n    NativeReady,")
a = "                    Some(Ok(NativeWorksheetStep::ArrayReady)) => PastePreparationStep::ArrayReady,"
s = edit(s, a, a + "\n                    Some(Ok(NativeWorksheetStep::ExistingArrays)) => PastePreparationStep::ExistingArrays,")
a = "/// 📦 Preserves the packet until all text, worksheet and error custody has returned."
s = edit(s, a, """/// 🚦 Keeps worksheet packet errors intact through original retirement.
pub(super) enum PastePreparationCloseStep {
    Ingress(NativePasteCloseStep),
    WorksheetFault(ActionPacketFailure),
}

""" + a)
s = edit(s, "    ) -> Result<NativePasteCloseStep, OriginalTurnFailure> {",
         "    ) -> Result<PastePreparationCloseStep, OriginalTurnFailure> {")
a = """            ingress.with_ready_packet(request, depth, cx, |handoff, context, cx| {
                this.worksheet.close(handoff, context, guard, cx)
            })?;
            return Ok(NativePasteCloseStep::Pending);"""
s = edit(s, a, """            let result = ingress.with_ready_packet(request, depth, cx, |handoff, context, cx| {
                this.worksheet.close(handoff, context, guard, cx)
            })?;
            return Ok(match result {
                Ok(_) => PastePreparationCloseStep::Ingress(NativePasteCloseStep::Pending),
                Err(error) => PastePreparationCloseStep::WorksheetFault(error),
            });""")
s = edit(s, "return Ok(NativePasteCloseStep::Pending);",
         "return Ok(PastePreparationCloseStep::Ingress(NativePasteCloseStep::Pending));")
s = edit(s, "        ingress.close(request, depth, &mut this.close_faults, cx)",
         "        ingress.close(request, depth, &mut this.close_faults, cx).map(PastePreparationCloseStep::Ingress)")
(out / "preparation.rs").write_text(s)

s = (out / "worksheet-work.rs").read_text()
a = """        if self.array_work.as_ref().and_then(StreamingArrayWork::decision) != Some(ArrayStreamStep::Ordinary) {
            return None;
        }
        self.index.as_mut().filter(|index| index.is_ready())
    }

    /// 🛡 Lends the exact scalar membership decision with the still-bound worksheet index.
    pub(super) fn scalar_array_work(&self) -> Option<&StreamingArrayWork> {
        self.array_work.as_ref().filter(|work| work.decision() == Some(ArrayStreamStep::Ordinary))
    }"""
s = edit(s, a, """        self.scalar_custody().map(|(_, index)| index)
    }

    /// 🛡 Lends the exact scalar membership decision alongside the still-bound worksheet index.
    pub(super) fn scalar_custody(&mut self) -> Option<(&StreamingArrayWork, &mut ActionWorksheetIndex)> {
        let work = self.array_work.as_ref().filter(|work| work.decision() == Some(ArrayStreamStep::Ordinary))?;
        let index = self.index.as_mut().filter(|index| index.is_ready())?;
        Some((work, index))
    }""")
(out / "worksheet-work.rs").write_text(s)

s = (generated / "paste-array-exclusion/occupied-literal.rs").read_text()
a = """&self, proof: &super::array_exclusion::PasteArrayExclusion<'_>,
        selection_index: usize, position: (u32, u32), effect: &RetainedAllocationEffect<'_>,"""
s = edit(s, a, """&self, work: &super::streaming_array_work::StreamingArrayWork,
        placement: &ScopedWorksheetPlacement<'_, '_>, route: &ScopedCellRoute<'_>,
        position: (u32, u32), effect: &RetainedAllocationEffect<'_>,""")
s = edit(s, """        if !self.accepts(effect) || !proof.authorizes(self.root, selection_index, position, effect)? {""",
         """        if !self.accepts(effect) || !self.matches_route(route, self.binding.path)
            || !work.authorizes(placement, route, position, effect)? {""")
(out / "occupied-literal.rs").write_text(s)

s = (generated / "paste-array-exclusion/preparation.rs").read_text()
s = edit(s, "array_exclusion::PasteArrayExclusion", "streaming_array_work::StreamingArrayWork")
s = edit(s, "array_exclusion: (&PasteArrayExclusion<'_>, usize),", "array_work: &StreamingArrayWork,")
s = edit(s, "read.require_array_exclusion(array_exclusion.0, array_exclusion.1, logical, effect)?;",
         "read.require_array_exclusion(array_work, placement, route, logical, effect)?;")
(out / "occupied-preparation.rs").write_text(s)
(out / "page-append.rs").write_bytes((generated / "paste-array-exclusion/page-append.rs").read_bytes())
