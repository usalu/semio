//! 🔗 Paid lexical checks over the package links of an authored worksheet insertion.

use super::XlsxDiff;
use crate::standards::v_ecma_376::subsets::base::schema::vocabulary::{
    WorksheetPartOrdinalCursor, WorksheetPartOrdinalStatus,
};

#[derive(Clone, Copy, Debug, Default)]
enum Stage {
    #[default]
    Owner,
    Target,
    Parent,
    Part,
    Override,
    Complete,
}

/// 🧭 Checks that the four authored worksheet lanes refer to the same workbook and part.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetInsertLinkCursor {
    stage: Stage,
    source: Option<usize>,
    ordinal: Option<usize>,
    target: WorksheetPartOrdinalCursor,
    offset: usize,
    parent_end: usize,
}

impl WorksheetInsertLinkCursor {
    /// ⏭ Advances lexical checks on the same immutable diff and returns its part ordinal once linked.
    pub fn advance(&mut self, diff: &XlsxDiff, maximum_work: usize) -> Result<(usize, Option<usize>), &'static str> {
        let source = std::ptr::from_ref(diff) as usize;
        if self.source.is_some_and(|held| held != source) {
            return Err("worksheet insertion diff changed");
        }
        if matches!(self.stage, Stage::Complete) {
            return Ok((0, self.ordinal));
        }
        if maximum_work == 0 {
            return Ok((0, None));
        }
        let shape = diff.worksheet_insert_shape().ok_or("worksheet insertion has unexpected edits")?;
        self.source = Some(source);
        let workbook = shape.workbook_part.as_bytes();
        let target = shape.relationship.row.target.as_bytes();
        let part = shape.part.row.path.as_bytes();
        let override_name = shape.override_entry.row.name.as_bytes();
        let mut remaining = maximum_work;
        while remaining != 0 {
            self.stage = match self.stage {
                Stage::Owner => {
                    if workbook.is_empty() || workbook.starts_with(b"/") {
                        return Err("invalid workbook part path");
                    }
                    if !match_bytes(shape.relationship_owner.as_bytes(), workbook, b"", &mut self.offset, &mut remaining, "worksheet relationship belongs to another workbook")? {
                        break;
                    }
                    self.offset = 0;
                    Stage::Target
                }
                Stage::Target => {
                    if target.starts_with(b"/") {
                        return Err("worksheet relationship target is not relative");
                    }
                    let (used, status) = self.target.advance(b"", target, remaining);
                    remaining -= used;
                    match status {
                        WorksheetPartOrdinalStatus::Pending => break,
                        WorksheetPartOrdinalStatus::Other => return Err("worksheet relationship target has no worksheet part ordinal"),
                        WorksheetPartOrdinalStatus::Occupied(ordinal) => self.ordinal = Some(ordinal),
                    }
                    Stage::Parent
                }
                Stage::Parent => {
                    let Some(index) = workbook.len().checked_sub(self.offset + 1) else {
                        self.offset = 0;
                        self.stage = Stage::Part;
                        continue;
                    };
                    remaining -= 1;
                    if workbook[index] == b'/' {
                        self.parent_end = index + 1;
                        self.offset = 0;
                        Stage::Part
                    } else {
                        self.offset += 1;
                        Stage::Parent
                    }
                }
                Stage::Part => {
                    if !match_bytes(part, &workbook[..self.parent_end], target, &mut self.offset, &mut remaining, "worksheet relationship target names a different part")? {
                        break;
                    }
                    self.offset = 0;
                    Stage::Override
                }
                Stage::Override => {
                    if !match_bytes(override_name, b"/", part, &mut self.offset, &mut remaining, "worksheet content-type override names a different part")? {
                        break;
                    }
                    self.stage = Stage::Complete;
                    return Ok((maximum_work - remaining, self.ordinal));
                }
                Stage::Complete => return Ok((maximum_work - remaining, self.ordinal)),
            };
        }
        Ok((maximum_work - remaining, None))
    }
}

pub(super) fn match_bytes(actual: &[u8], first: &[u8], last: &[u8], offset: &mut usize, work: &mut usize, mismatch: &'static str) -> Result<bool, &'static str> {
    if first.len().checked_add(last.len()) != Some(actual.len()) {
        return Err(mismatch);
    }
    while *offset < actual.len() && *work != 0 {
        let expected = if *offset < first.len() { first[*offset] } else { last[*offset - first.len()] };
        *work -= 1;
        if actual[*offset] != expected {
            return Err(mismatch);
        }
        *offset += 1;
    }
    Ok(*offset == actual.len())
}
