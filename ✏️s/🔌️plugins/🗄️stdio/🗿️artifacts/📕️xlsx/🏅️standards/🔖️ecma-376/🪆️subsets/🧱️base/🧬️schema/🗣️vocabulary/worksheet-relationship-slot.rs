//! 🔗 Prepares a worksheet relationship identity and dialect from one workbook owner.

use super::{
    sheet_id::{first_free_ordinal, ordinal_occupancy_words, record_ordinal, SheetIdCursor, SheetIdStatus},
    REL_TYPE_WORKSHEET, REL_TYPE_WORKSHEET_STRICT, R_NS, R_NS_STRICT, SML_NS_STRICT,
};

/// 🔏 Chooses a local declaration and relationship ID attribute without shadowing the sheet element.
pub fn authored_worksheet_relationship_attributes(sheet_qname: &str) -> (&'static str, &'static str) {
    authored_worksheet_relationship_attributes_for_prefix(sheet_qname.split_once(':').map_or("", |(prefix, _)| prefix))
}

/// 🔏 Chooses the same local relationship attributes from the proven sheet element prefix.
pub fn authored_worksheet_relationship_attributes_for_prefix(prefix: &str) -> (&'static str, &'static str) {
    if prefix == "r" { ("xmlns:rels", "rels:id") } else { ("xmlns:r", "r:id") }
}

/// 🗺️ The Office relationship namespace to use when adding a worksheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorksheetRelationshipDialect {
    Transitional,
    Strict,
}

impl WorksheetRelationshipDialect {
    /// 📖 Defaults to the worksheet namespace corresponding to the workbook dialect.
    pub fn from_workbook(namespace: &str) -> Self {
        if namespace == SML_NS_STRICT {
            Self::Strict
        } else {
            Self::Transitional
        }
    }

    /// 🏷️ Returns the namespace bound by the authored relationship attribute.
    pub fn namespace(self) -> &'static str {
        match self {
            Self::Transitional => R_NS,
            Self::Strict => R_NS_STRICT,
        }
    }

    /// 📎 Returns the exact OPC relationship type for this worksheet dialect.
    pub fn relationship_type(self) -> &'static str {
        match self {
            Self::Transitional => REL_TYPE_WORKSHEET,
            Self::Strict => REL_TYPE_WORKSHEET_STRICT,
        }
    }

    fn from_worksheet_type(relationship_type: &str) -> Option<Self> {
        match relationship_type {
            REL_TYPE_WORKSHEET => Some(Self::Transitional),
            REL_TYPE_WORKSHEET_STRICT => Some(Self::Strict),
            _ => None,
        }
    }
}

/// 📍 The first unclaimed prefixed relationship ordinal and the workbook's worksheet dialect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorksheetRelationshipChoice {
    pub ordinal: usize,
    pub dialect: WorksheetRelationshipDialect,
}

#[derive(Clone, Copy, Debug)]
enum Stage {
    Clear(usize),
    Read,
    Digits,
    Record(Option<usize>),
    Select(usize),
    Complete(WorksheetRelationshipChoice),
}

/// 📦 Inspects workbook edges and tracks occupied canonical rId values under bounded work.
#[derive(Clone, Copy, Debug)]
pub struct WorksheetRelationshipAllocator {
    index: usize,
    parser: SheetIdCursor,
    dialect: Option<WorksheetRelationshipDialect>,
    stage: Stage,
}

impl Default for WorksheetRelationshipAllocator {
    fn default() -> Self {
        Self { index: 0, parser: SheetIdCursor::default(), dialect: None, stage: Stage::Clear(0) }
    }
}

impl WorksheetRelationshipAllocator {
    /// 📏 Quotes occupancy words from the original relationship count.
    pub fn required_words(edge_count: usize) -> Result<usize, &'static str> {
        Ok(ordinal_occupancy_words(search_limit(edge_count)?))
    }

    /// ⏭️ Reads at most the granted lexical units from the same immutable relationship owner.
    pub fn advance<'a>(
        &mut self,
        edge_count: usize,
        mut edge: impl FnMut(usize) -> Option<(&'a str, &'a str)>,
        fallback: WorksheetRelationshipDialect,
        words: &mut [u64],
        maximum_work: usize,
    ) -> Result<(usize, Option<WorksheetRelationshipChoice>), &'static str> {
        let limit = search_limit(edge_count)?;
        if words.len() != ordinal_occupancy_words(limit) {
            return Err("worksheet relationship workspace has the wrong size");
        }
        if let Stage::Complete(choice) = self.stage {
            return Ok((0, Some(choice)));
        }
        let mut used = 0;
        while used < maximum_work {
            self.stage = match self.stage {
                Stage::Clear(index) if index == words.len() => Stage::Read,
                Stage::Clear(index) => {
                    words[index] = 0;
                    used += 1;
                    Stage::Clear(index + 1)
                }
                Stage::Read if self.index == edge_count => Stage::Select(0),
                Stage::Read => {
                    let (id, relationship_type) = edge(self.index).ok_or("worksheet relationship owner changed")?;
                    if self.dialect.is_none() {
                        self.dialect = WorksheetRelationshipDialect::from_worksheet_type(relationship_type);
                    }
                    used += 1;
                    match id.strip_prefix("rId").and_then(|digits| digits.as_bytes().first()) {
                        Some(b'1'..=b'9') => Stage::Digits,
                        _ => Stage::Record(None),
                    }
                }
                Stage::Digits => {
                    let (id, _) = edge(self.index).ok_or("worksheet relationship owner changed")?;
                    let digits = id.strip_prefix("rId").ok_or("worksheet relationship ID changed")?;
                    let (work, status) = self.parser.advance(digits, maximum_work - used);
                    used += work;
                    match status {
                        SheetIdStatus::Pending => break,
                        SheetIdStatus::Value(ordinal) => Stage::Record(usize::try_from(ordinal).ok()),
                        SheetIdStatus::Invalid => Stage::Record(None),
                    }
                }
                Stage::Record(ordinal) => {
                    if let Some(ordinal) = ordinal {
                        record_ordinal(words, ordinal);
                    }
                    self.index += 1;
                    self.parser = SheetIdCursor::default();
                    used += 1;
                    Stage::Read
                }
                Stage::Select(index) => {
                    let word = *words.get(index).ok_or("worksheet relationship IDs are exhausted")?;
                    used += 1;
                    if let Some(ordinal) = first_free_ordinal(index, word, limit) {
                        let choice = WorksheetRelationshipChoice { ordinal, dialect: self.dialect.unwrap_or(fallback) };
                        self.stage = Stage::Complete(choice);
                        return Ok((used, Some(choice)));
                    }
                    Stage::Select(index + 1)
                }
                Stage::Complete(choice) => return Ok((used, Some(choice))),
            };
        }
        Ok((used, None))
    }
}

fn search_limit(edge_count: usize) -> Result<usize, &'static str> {
    edge_count.checked_add(1).ok_or("worksheet relationship inventory capacity overflow")
}

#[cfg(test)]
mod prefix_tests {
    use super::*;

    #[test]
    fn prefix_choice_matches_cold_qualified_name() {
        for (prefix, name) in [("", "sheet"), ("r", "r:sheet"), ("s", "s:sheet")] {
            assert_eq!(authored_worksheet_relationship_attributes_for_prefix(prefix), authored_worksheet_relationship_attributes(name));
        }
    }
}
