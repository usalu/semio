from pathlib import Path
import hashlib
import json

t=Path(__file__).resolve().parent
g=t/"🗑️generated"
o=g/"paste-worksheet-work"
o.mkdir(exist_ok=True)
entries=[]
def patch(s,a,z):
    assert s.count(a)==1,a
    return s.replace(a,z)
def write(name,s,base):
    f=o/name
    with f.open("x") as handle: handle.write(s)
    digest=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
    entries.append({"candidate":name,"prior":digest(base),"sha256":digest(f)})
p=g/"ingress-handoff-context"/"transition-after.rs"
s=p.read_text()
s=patch(s,"/// 📏 Quotes consuming one settled ingress receipt and changing the private phase.", "/// 📏 Quotes the current ingress receipt or the retained terminal phase change.")
s=patch(s,"pub(super) fn ingress_handoff_demand() -> RetirementDemand {\n    RetirementDemand { copy_bytes: size_of::<Option<AdvanceHandoff>>() + size_of::<PastePhase>(), depth: 1, ..Default::default() }",
    """pub(super) fn ingress_handoff_demand(status: Option<ActionPacketStatus>) -> RetirementDemand {
    let copy_bytes = size_of::<PastePhase>() + if matches!(status, None | Some(ActionPacketStatus::Pending)) {
        size_of::<Option<AdvanceHandoff>>()
    } else { 0 };
    RetirementDemand { copy_bytes, depth: 1, ..Default::default() }""")
s=patch(s,"Some(ActionPacketStatus::Text) if packet.is_some() && source.is_none()", "Some(ActionPacketStatus::Text) if context.packet.is_some() && context.source.is_none()")
s=patch(s,"let demand = ingress_handoff_demand();", "let demand = ingress_handoff_demand(proof.status());")
s=patch(s,"        *handoff = None;", "        if next == PastePhase::Ingress { *handoff = None; }")
write("ingress-transition.rs",s,p)

p=g/"rev-discovery"/"reserved-worksheet-cursor.rs"
s=p.read_text()
a=s.index("    /// 📚 Advances")
s=s[:a]+"""    /// 🔎 Reports published cursor custody even while the revision session holds the box.
    pub(super) fn ready_for_discovery(&self) -> bool {
        !self.revision.empty() || self.cursor.as_deref().is_some_and(|cursor| self.birth.published_cursor_matches(cursor))
    }

    /// 🔏 Seals the completed discovery authority against the original published cursor.
    pub(super) fn seal_discovery(
        &mut self, discovery: &mut WorksheetDiscoveryWork, read: WorksheetReadView<'_>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !self.revision.empty() { return Err(invalid().into()); }
        let (birth, cursor) = self.discovery_parts().ok_or_else(invalid)?;
        discovery.seal_borrowed(&WorksheetDiscoveryContext::ordinal(birth)?, cursor, read, cx)
    }

"""+s[a:]
write("reserved-worksheet-cursor.rs",s,p)
p=t/"native-paste-worksheet-work.inc"
s=p.read_text()
a=s.index("        if let Some(index) = self.index.as_mut()")
z=s.index("                let packet =",a)
s=s[:a]+"""        if self.index.as_ref().is_some_and(ActionWorksheetIndex::terminal_is_empty) {
            let progress = funded_slot(cx, size_of::<Option<ActionWorksheetIndex>>(), || self.index = None)?;
            return Ok(InteractiveJobCloseStep::Pending { progress });
        }
        if let Some(index) = self.index.as_mut() {
            return guard.with_original_retirement_snapshot(request, cx, |_, cx| {
"""+s[z:]
write("worksheet-work.rs",s,p)
with (o/"manifest.json").open("x") as handle: json.dump(entries,handle,ensure_ascii=False,indent=2)
print(o)
