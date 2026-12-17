from pathlib import Path
import hashlib
import json

ticket=Path(__file__).resolve().parent
g=ticket/"🗑️generated"
out=g/"rev-discovery"
out.mkdir(exist_ok=True)
entries=[]
def patch(s,a,z):
    assert s.count(a)==1,a
    return s.replace(a,z)
def write(name,s,base):
    f=out/name
    with f.open("x") as handle: handle.write(s)
    digest=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
    entries.append({"candidate":name,"prior":digest(base),"sha256":digest(f)})

prior=g/"worksheet-borrowed-discovery"/"discovery.rs"
s=prior.read_text()
a="        ingress.check_cursor(cursor, read)?;\n        let completed = cursor.retained_revision_count();"
s=patch(s,a,"""        self.acknowledge_revision_with_result(ingress, cursor, read, snapshot, None, cx)
    }

    /// ✅ Consumes the actual reserved revision result and acknowledgment in the same paid turn.
    pub fn acknowledge_revision_result_borrowed(
        &mut self, ingress: &WorksheetDiscoveryContext<'_>, cursor: &WorksheetAddressCursor, read: WorksheetReadView<'_>,
        snapshot: &Arc<XlsxSnapshot>, result: &mut Option<Result<(), &'static str>>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if *result != Some(Ok(())) { return Err(ValueError::invariant("worksheet revision has no successful result").into()); }
        self.acknowledge_revision_with_result(ingress, cursor, read, snapshot, Some(result), cx)
    }

    /// 📏 Quotes paid acknowledgment of both the discovery frontier and reserved revision result.
    pub fn revision_result_acknowledgement_demand() -> RetirementDemand {
        let mut demand = Self::revision_acknowledgement_demand();
        demand.copy_bytes += size_of::<Option<Result<(), &'static str>>>();
        demand
    }

    fn acknowledge_revision_with_result(
        &mut self, ingress: &WorksheetDiscoveryContext<'_>, cursor: &WorksheetAddressCursor, read: WorksheetReadView<'_>,
        snapshot: &Arc<XlsxSnapshot>, result: Option<&mut Option<Result<(), &'static str>>>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        ingress.check_cursor(cursor, read)?;
        let completed = cursor.retained_revision_count();""")
s=patch(s,"""        paid_input_step(cx, Self::revision_acknowledgement_demand(), 1, || {
            self.outcome = None;
            self.completed_revisions = completed;
        })""","""        let demand = if result.is_some() { Self::revision_result_acknowledgement_demand() }
        else { Self::revision_acknowledgement_demand() };
        paid_input_step(cx, demand, 1, || {
            self.outcome = None;
            self.completed_revisions = completed;
            if let Some(result) = result { *result = None; }
        })""")
write("discovery.rs",s,prior)
prior=g/"worksheet-reserved-cursor"/"reserved-worksheet-cursor.rs"
s=prior.read_text()
s=patch(s,"InteractiveJobCloseStep, OriginalSourceBinding, OriginalTurnFailure, StepContext", "InteractiveJobCloseStep, OriginalSourceBinding, OriginalTurnFailure, StepContext, receive_original_retained_work")
s=patch(s,"{WorksheetReadView, worksheet_cursor::", """{WorksheetReadView, reserved_revision_source::ReservedWorksheetRevisionSource,
    session::{ReservedWorksheetRevisionSession, WorksheetRevisionSessionPhase}, worksheet_cursor::""")
s=patch(s,"    cursor: Option<Box<WorksheetAddressCursor>>,","    cursor: Option<Box<WorksheetAddressCursor>>,\n    revision: ReservedWorksheetRevision,")
a=s.index("        let (birth, cursor) = self.discovery_parts()")
z=s.index("    /// ♻ Quotes",a)
s=s[:a]+"""        guard.with_original_preparation(request, cx, |original, cx| {
            let read = WorksheetReadView::reserved(&original)?;
            if !self.birth.issued_view_matches(read) { return Err(invalid().into()); }
            if discovery.revision_pending() {
                return self.revision.advance(&mut self.cursor, &self.birth, discovery, read, &request.snapshot, cx);
            }
            if !self.revision.empty() { return Err(invalid().into()); }
            let (birth, cursor) = self.discovery_parts().ok_or_else(invalid)?;
            let selection = WorksheetDiscoveryContext::ordinal(birth)?;
            let step = discovery.advance_borrowed(&selection, cursor, read, &request.snapshot, cx)?;
            Ok(match step {
                WorksheetDiscoveryStep::Revision => WorksheetDiscoveryStep::Progress,
                step => step,
            })
        })
    }

"""+s[z:]
s=patch(s,"        if self.cursor.is_some() { worksheet_cursor_close_demand(&self.cursor, owner) }",
    "        if !self.revision.empty() { return self.revision.close_demand(&self.cursor); }\n        if self.cursor.is_some() { worksheet_cursor_close_demand(&self.cursor, owner) }")
s=patch(s,"        if self.cursor.is_some() { retire_worksheet_cursor(&mut self.cursor, owner, self.binding, cx) }",
    "        if !self.revision.empty() { return Err(invalid().into()); }\n        if self.cursor.is_some() { retire_worksheet_cursor(&mut self.cursor, owner, self.binding, cx) }")
s=patch(s,"            self.close_step(original.read().get(), cx)", """            let read = WorksheetReadView::reserved(&original)?;
            if !self.revision.empty() { return self.revision.close(&mut self.cursor, read, cx); }
            self.close_step(read.snapshot(), cx)""")
s=patch(s,"        self.cursor.is_none() && self.birth.terminal_is_empty()", "        self.revision.empty() && self.cursor.is_none() && self.birth.terminal_is_empty()")
point=s.index("    /// 📭 Reports")
s=s[:point]+"""    /// 🧹 Drains revision and discovery before releasing their exact published cursor.
    pub(super) fn close_discovery_original<A: ArtifactApp<Snapshot = XlsxSnapshot>>(
        &mut self, discovery: &mut WorksheetDiscoveryWork, request: &ArtifactReservedToolJobRequest<A>,
        guard: &ArtifactReservedSnapshotGuard, cx: &mut StepContext<'_>,
    ) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        guard.with_original_retirement_snapshot(request, cx, |original, cx| {
            let read = WorksheetReadView::reserved(&original)?;
            if original.source_binding() != self.binding { return Err(invalid().into()); }
            if !self.revision.empty() { return self.revision.close(&mut self.cursor, read, cx); }
            if !discovery.terminal_is_empty() {
                let (birth, cursor) = self.discovery_parts().ok_or_else(invalid)?;
                let selection = WorksheetDiscoveryContext::ordinal(birth)?;
                let step = discovery.close_step_borrowed(&selection, cursor, read, cx)?;
                return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() });
            }
            self.close_step(read.snapshot(), cx)
        })
    }

"""+s[point:]
s=patch(s,"            cursor.birth.advance_view(view,","            if !cursor.revision.empty() { return Ok(true); }\n            cursor.birth.advance_view(view,")
s=patch(s,"lease, owner, ordinal), cursor: None });","lease, owner, ordinal), cursor: None, revision: ReservedWorksheetRevision::default() });")
lane=(ticket/"worksheet-revision-discovery-lane.inc").read_text()
write("reserved-worksheet-cursor.rs",s+"\n"+lane,prior)
with (out/"lane.rs").open("x") as f: f.write(lane)
with (out/"manifest.json").open("x") as f: json.dump(entries,f,ensure_ascii=False,indent=2)
print(out)
