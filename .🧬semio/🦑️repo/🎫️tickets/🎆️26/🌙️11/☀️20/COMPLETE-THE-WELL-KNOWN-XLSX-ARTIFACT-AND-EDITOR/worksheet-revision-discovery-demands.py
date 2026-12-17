from pathlib import Path
import hashlib
import json

ticket=Path(__file__).resolve().parent
d=ticket/"🗑️generated"/"rev-discovery"
f=d/"reserved-worksheet-cursor.rs"
s=f.read_text()
a=s.index("    /// 🔒 Uses the reserved job's pinned snapshot")
z=s.index("    /// 🧹 Drains revision",a)
s=s[:a]+s[z:]
s=s.replace("fn close_discovery_original<A","fn close_original<A",1)
s=s.replace("pub(super) fn close_step(&mut self,","fn close_step(&mut self,",1)
a=s.index("    /// ♻ Quotes the next owned cursor")
s=s[:a]+"""    /// 📏 Quotes the current revision phase or discovery operation under the same read.
    pub(super) fn discovery_demand(
        &self, discovery: &WorksheetDiscoveryWork, read: WorksheetReadView<'_>,
    ) -> Result<RetirementDemand, ValueError> {
        if !self.birth.issued_view_matches(read) { return Err(invalid()); }
        if discovery.revision_pending() { return self.revision.demand(&self.cursor); }
        if !self.revision.empty() { return Err(invalid()); }
        let cursor = self.cursor.as_deref().filter(|cursor| self.birth.published_cursor_matches(cursor)).ok_or_else(invalid)?;
        discovery.demand_borrowed(&WorksheetDiscoveryContext::ordinal(&self.birth)?, cursor, read)
    }

    /// 🧾 Quotes cleanup using the original read held by the reserved request.
    pub(super) fn close_discovery_demand(
        &self, discovery: &WorksheetDiscoveryWork, read: WorksheetReadView<'_>, copy: usize,
    ) -> Result<RetirementDemand, ValueError> {
        if !self.revision.empty() { return self.revision.close_demand(&self.cursor); }
        if discovery.terminal_is_empty() { return self.close_demand(read.snapshot()); }
        let cursor = self.cursor.as_deref().filter(|cursor| self.birth.published_cursor_matches(cursor)).ok_or_else(invalid)?;
        discovery.close_demand_borrowed(&WorksheetDiscoveryContext::ordinal(&self.birth)?, cursor, read, copy)
    }

"""+s[a:]
addition="""    fn demand(&self, cursor: &Option<Box<WorksheetAddressCursor>>) -> Result<RetirementDemand, ValueError> {
        if let Some(session) = self.session.as_ref() {
            if session.phase(cursor, &self.source) == WorksheetRevisionSessionPhase::Complete {
                return Ok(ReservedWorksheetRevisionSession::retirement_demand());
            }
            return Ok(session.demand(cursor, &self.source)?.0);
        }
        Ok(match (self.source.is_some(), self.result.is_some()) {
            (false, true) => WorksheetDiscoveryWork::revision_result_acknowledgement_demand(),
            (true, false) => ReservedWorksheetRevisionSession::birth_demand(),
            _ => ReservedWorksheetRevisionSource::demand(),
        })
    }

"""
a=s.index("    fn close_demand(&self, cursor:")
s=s[:a]+addition+s[a:]
f.write_text(s)
f=d/"lane.rs"
s=f.read_text()
a=s.index("    fn close_demand(&self, cursor:")
f.write_text(s[:a]+addition+s[a:])
f=d/"manifest.json"
rows=json.loads(f.read_text())
for row in rows:
    row["sha256"]=hashlib.sha256((d/row["candidate"]).read_bytes()).hexdigest()
f.write_text(json.dumps(rows,ensure_ascii=False,indent=2))
