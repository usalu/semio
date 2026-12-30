//! 🔗️ Reopens OPC relationship coordinates under the same captured original Store read.

use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use super::thread_source_custody::ThreadOriginal;
use super::thread_opc_relations::{Cursor, Kind, Outcome};

fn stale() -> ValueError { ValueError::literal(ValueRefusalKind::Canceled, "original thread relationship source changed") }

/// 🪢 Holds the original issued snapshot read and a previously qualified part-owner path.
/// The path must come from the same resident worksheet/workbook owner selection; this driver
/// does not itself qualify workbook membership or grant write authority.
pub struct RelationshipRead<'a> {
    source: ThreadOriginal<'a, XlsxSnapshot>,
    owner: &'a str,
    kind: Kind,
    cursor: Option<Cursor>,
    failed: bool,
}

impl<'a> RelationshipRead<'a> {
    pub fn new(source: ThreadOriginal<'a, XlsxSnapshot>, owner: &'a str, kind: Kind) -> Result<Self, ValueError> {
        if owner.is_empty() || owner.len() > 1024 { return Err(stale()) }
        source.check()?;
        Ok(Self { source, owner, kind, cursor: None, failed: false })
    }

    /// ⏭️ Reopens the same original relationship slice in one bounded authenticated turn.
    pub fn advance(&mut self, fuel: usize) -> Result<(usize, Option<Outcome>), ValueError> {
        if self.failed { return Err(stale()) }
        let owner = self.owner;
        let kind = self.kind;
        let cursor = &mut self.cursor;
        let result = self.source.turn(|snapshot| {
            let rows = snapshot.opc.relationships_for(owner);
            let cursor = cursor.get_or_insert_with(|| Cursor::new(kind, rows));
            Ok(cursor.advance(rows, fuel))
        });
        if result.is_err() { self.failed = true }
        result
    }

    /// 🔁️ Returns the checked read to the owning projection once scanning is complete.
    pub fn into_source(self) -> ThreadOriginal<'a, XlsxSnapshot> { self.source }
}
