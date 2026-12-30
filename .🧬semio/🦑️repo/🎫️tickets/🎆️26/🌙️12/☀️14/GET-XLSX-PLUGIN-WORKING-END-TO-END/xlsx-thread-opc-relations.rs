//! 🔗️ Incremental selection of an existing typed OPC relationship.
//! The caller must execute every turn under the exact original SnapshotRead authority.

use semio_s_artifact_stdio_zip::opc::{OpcRelationship, OpcTargetMode};

const THREAD: &str = "http://schemas.microsoft.com/office/2017/10/relationships/threadedComment";
const PERSON: &str = "http://schemas.microsoft.com/office/2017/10/relationships/person";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind { Thread, Person }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome { Found(usize), Absent, Invalid }

/// 🧭️ Retains only fixed coordinates into the same original relationship slice.
pub struct Cursor {
    kind: Kind,
    source: usize,
    length: usize,
    outer: usize,
    inner: usize,
    selected: Option<usize>,
    output: Option<Outcome>,
}

impl Cursor {
    pub fn new(kind: Kind, rows: &[OpcRelationship]) -> Self {
        Self { kind, source: rows.as_ptr() as usize, length: rows.len(), outer: 0, inner: 0,
            selected: None, output: (rows.len() > 256).then_some(Outcome::Invalid) }
    }

    /// ⏭️ Inspects at most one bounded record or identity pair per unit of work.
    pub fn advance(&mut self, rows: &[OpcRelationship], fuel: usize) -> (usize, Option<Outcome>) {
        if rows.as_ptr() as usize != self.source || rows.len() != self.length {
            self.output = Some(Outcome::Invalid);
            return (0, self.output)
        }
        if self.output.is_some() { return (0, self.output) }
        let mut work = 0;
        while work < fuel && self.output.is_none() {
            work += 1;
            if self.outer == rows.len() {
                self.output = Some(self.selected.map_or(Outcome::Absent, Outcome::Found));
                break
            }
            let row = &rows[self.outer];
            if row.id.is_empty() || row.id.len() > 256 || row.rel_type.len() > 256 || row.target.len() > 1024 {
                self.output = Some(Outcome::Invalid);
                break
            }
            if self.inner < self.outer {
                if rows[self.inner].id == row.id { self.output = Some(Outcome::Invalid) }
                self.inner += 1;
                continue
            }
            let expected = match self.kind { Kind::Thread => THREAD, Kind::Person => PERSON };
            if row.rel_type == expected {
                if self.selected.is_some() || row.target.is_empty() || row.target_mode != OpcTargetMode::Internal {
                    self.output = Some(Outcome::Invalid);
                    break
                }
                self.selected = Some(self.outer);
            }
            self.outer += 1;
            self.inner = 0;
        }
        (work, self.output)
    }
}
