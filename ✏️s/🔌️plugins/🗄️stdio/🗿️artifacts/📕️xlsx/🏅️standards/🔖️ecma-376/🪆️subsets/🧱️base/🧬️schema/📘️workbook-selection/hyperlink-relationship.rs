//! 🔗️ Paid lookup of one worksheet-owned hyperlink relationship.

use semio_s_artifact_stdio_zip_opc::opc::{OpcRelationship, OpcTargetMode};

/// 🚦 The outcome of an exact relationship lookup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HyperlinkRelationshipResult { Missing, Ambiguous, Invalid, Ready }

/// 🧭 Scans an immutable relationship owner and compares IDs and types under a work grant.
#[derive(Default)]
pub struct HyperlinkRelationshipCursor {
    source: usize,
    source_len: usize,
    id: usize,
    id_len: usize,
    kind: usize,
    kind_len: usize,
    index: usize,
    offset: usize,
    candidate: Option<usize>,
    invalid: bool,
    internal: bool,
    phase: u8,
    result: Option<HyperlinkRelationshipResult>,
}

impl HyperlinkRelationshipCursor {
    /// ⏭ Advances without copying relationship metadata or exceeding the supplied work.
    pub fn advance(&mut self, relations: &[OpcRelationship], id: &str, kind: &str, maximum_work: usize) -> Result<(usize, bool), &'static str> {
        self.advance_mode(relations, id, kind, false, maximum_work)
    }

    /// 📄 Resolves an internal worksheet relationship with the same uniqueness checks.
    pub fn advance_internal(&mut self, relations: &[OpcRelationship], id: &str, kind: &str, maximum_work: usize) -> Result<(usize, bool), &'static str> {
        self.advance_mode(relations, id, kind, true, maximum_work)
    }

    fn advance_mode(&mut self, relations: &[OpcRelationship], id: &str, kind: &str, internal: bool, maximum_work: usize) -> Result<(usize, bool), &'static str> {
        if id.is_empty() || kind.is_empty() { return Err("invalid hyperlink relationship identity"); }
        if self.phase != 0 && (self.source != relations.as_ptr() as usize || self.source_len != relations.len()
            || self.id != id.as_ptr() as usize || self.id_len != id.len()
            || self.kind != kind.as_ptr() as usize || self.kind_len != kind.len() || self.internal != internal) {
            return Err("hyperlink relationship source changed");
        }
        if maximum_work == 0 { return Ok((0, self.result.is_some())); }
        let mut used = 0;
        if self.phase == 0 {
            self.source = relations.as_ptr() as usize;
            self.source_len = relations.len();
            self.id = id.as_ptr() as usize;
            self.id_len = id.len();
            self.kind = kind.as_ptr() as usize;
            self.kind_len = kind.len();
            self.internal = internal;
            self.phase = 1;
            used += 1;
        }
        while used < maximum_work && self.result.is_none() {
            if self.phase == 1 {
                used += 1;
                let Some(relation) = relations.get(self.index) else {
                    self.result = Some(if self.candidate.is_none() { HyperlinkRelationshipResult::Missing } else if self.invalid { HyperlinkRelationshipResult::Invalid } else { HyperlinkRelationshipResult::Ready });
                    break;
                };
                if relation.id.len() != id.len() { self.index += 1; continue; }
                self.offset = 0;
                self.phase = 2;
            } else if self.phase == 2 {
                let relation = relations.get(self.index).ok_or("hyperlink relationship changed")?;
                if self.offset < id.len() {
                    used += 1;
                    if relation.id.as_bytes()[self.offset] != id.as_bytes()[self.offset] {
                        self.index += 1;
                        self.phase = 1;
                        continue;
                    }
                    self.offset += 1;
                } else {
                    used += 1;
                    if self.candidate.is_some() {
                        self.result = Some(HyperlinkRelationshipResult::Ambiguous);
                    } else {
                        self.candidate = Some(self.index);
                        self.phase = 3;
                    }
                }
            } else if self.phase == 3 {
                let relation = relations.get(self.index).ok_or("hyperlink relationship changed")?;
                used += 1;
                if relation.target_mode != if internal { OpcTargetMode::Internal } else { OpcTargetMode::External } || relation.rel_type.len() != kind.len() {
                    self.invalid = true;
                    self.index += 1;
                    self.phase = 1;
                } else {
                    self.offset = 0;
                    self.phase = 4;
                }
            } else {
                let relation = relations.get(self.index).ok_or("hyperlink relationship changed")?;
                if self.offset < kind.len() {
                    used += 1;
                    if relation.rel_type.as_bytes()[self.offset] != kind.as_bytes()[self.offset] {
                        self.invalid = true;
                        self.index += 1;
                        self.phase = 1;
                        continue;
                    }
                    self.offset += 1;
                } else {
                    used += 1;
                    self.index += 1;
                    self.phase = 1;
                }
            }
        }
        Ok((used, self.result.is_some()))
    }

    /// 📍 Returns the completed status.
    pub fn result(&self) -> Option<HyperlinkRelationshipResult> { self.result }

    /// 🔗 Borrows the exact authored target only from the same authenticated owner.
    pub fn target<'a>(&self, relations: &'a [OpcRelationship]) -> Option<&'a str> {
        if self.result != Some(HyperlinkRelationshipResult::Ready) || self.source != relations.as_ptr() as usize || self.source_len != relations.len() { return None; }
        Some(relations.get(self.candidate?)?.target.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_relationships_use_one_unit_grants() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/hyperlink-relationships.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let relations: Vec<OpcRelationship> = case["relations"].as_array().unwrap().iter().map(|row| OpcRelationship {
                id: row["id"].as_str().unwrap().into(), rel_type: row["type"].as_str().unwrap().into(),
                target: row["target"].as_str().unwrap().into(),
                target_mode: if row["mode"] == "External" { OpcTargetMode::External } else { OpcTargetMode::Internal },
            }).collect();
            let id = case["id"].as_str().unwrap();
            let kind = case["type"].as_str().unwrap();
            let expected = match case["result"].as_str().unwrap() {
                "ready" => HyperlinkRelationshipResult::Ready,
                "missing" => HyperlinkRelationshipResult::Missing,
                "invalid" => HyperlinkRelationshipResult::Invalid,
                _ => HyperlinkRelationshipResult::Ambiguous,
            };
            let mut cursor = HyperlinkRelationshipCursor::default();
            for _ in 0..8192 {
                let (used, done) = if case["expectedMode"] == "Internal" { cursor.advance_internal(&relations, id, kind, 1) } else { cursor.advance(&relations, id, kind, 1) }.unwrap();
                assert!(used <= 1);
                if done { break; }
            }
            assert_eq!(cursor.result(), Some(expected), "{}", case["name"]);
            if expected == HyperlinkRelationshipResult::Ready { assert_eq!(cursor.target(&relations), case["relations"][0]["target"].as_str()); }
            else { assert!(cursor.target(&relations).is_none()); }
        }
    }
}
