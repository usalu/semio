//! 📘 Bounded workbook and ordered entry discovery without retained authority.
use crate::{WorkbookRelationshipCursor,WorksheetPartCursor,workbook_entries::{WorkbookEntriesCursor,WorkbookEntryStatus},workbook_source::{WorkbookPartStorage,WorkbookXmlPart}};
use semio_s_artifact_stdio_zip_opc::opc::RelationshipTargetCursor;

/// 🚦 Pure workbook discovery states; scheduling waits belong to the caller.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorkbookDiscoveryStep { Progress, NeedPathBytes(usize), Entry, Complete }

/// 🧭 Allocation-free workbook discovery state, advanced only with an authenticated source and a paid turn.
#[derive(Default)]
pub struct WorkbookDiscoveryCursor {
    relationship: WorkbookRelationshipCursor,
    target: RelationshipTargetCursor,
    part: WorksheetPartCursor,
    entries: WorkbookEntriesCursor,
    phase: u8,
    acknowledged: usize,
}

impl WorkbookDiscoveryCursor {
    /// 🔎 Reports the next bounded action without consuming a sheet entry.
    pub fn status(&self, snapshot: &impl WorkbookPartStorage, path: &[u8]) -> Result<WorkbookDiscoveryStep, &'static str> {
        if self.phase == 4 { return Ok(WorkbookDiscoveryStep::Complete); }
        if self.phase == 3 && self.entry(snapshot)?.is_some() { return Ok(WorkbookDiscoveryStep::Entry); }
        if self.phase == 1 {
            let target = self.relationship.target(snapshot.opc_package()).ok_or_else(|| "workbook relationship missing")?;
            let need = RelationshipTargetCursor::required_capacity(b"", target);
            if path.len() < need { return Ok(WorkbookDiscoveryStep::NeedPathBytes(need)); }
        }
        Ok(WorkbookDiscoveryStep::Progress)
    }

    /// 🧬 Borrows the validated workbook namespace from the original source.
    pub fn workbook_namespace<'a>(&self, snapshot: &'a impl WorkbookPartStorage) -> Result<Option<&'a str>, &'static str> {
        let Some(root) = self.workbook_root(snapshot)? else { return Ok(None); };
        self.entries.namespace(root)
    }

    /// 🌳 Borrows the held sheet entry and its original workbook ancestors.
    pub fn entry_ancestors<'a>(&self, snapshot: &'a impl WorkbookPartStorage) -> Result<Option<(&'a semio_s_artifact_stdio_xml::schema::snapshot::XmlNode, &'a semio_s_artifact_stdio_xml::schema::snapshot::XmlNode, &'a semio_s_artifact_stdio_xml::schema::snapshot::XmlNode)>, &'static str> {
        if self.phase != 3 { return Ok(None); }
        let index = self.part.part_index().ok_or("workbook part absent")?;
        let root = snapshot.xml_part_at(index).and_then(WorkbookXmlPart::root_element).ok_or("workbook root absent")?;
        self.entries.entry_ancestors(root)
    }

    /// ✅ Reports whether the original roster was fully enumerated.
    pub fn is_complete(&self) -> bool { self.phase == 4 }

    /// 🔢 Reports the number of ordered sheet entries already acknowledged.
    pub fn acknowledged(&self) -> usize { self.acknowledged }

    /// 🔗 Borrows the already normalized workbook path from caller-owned storage.
    pub fn workbook_path<'a>(&self, path: &'a [u8]) -> Result<Option<&'a [u8]>, &'static str> {
        if self.phase < 2 { return Ok(None); }
        let range = self.target.result_range(path.len()).ok_or_else(|| "workbook path incomplete")?;
        Ok(Some(&path[range]))
    }

    /// 🔢 Returns the selected workbook relationship and part indices.
    pub fn workbook_relationship_index(&self) -> Option<usize> { self.relationship.relationship_index() }

    /// 📄 Returns the selected workbook part index.
    pub fn workbook_part_index(&self) -> Option<usize> { self.part.part_index() }

    /// 📘 Borrows the selected workbook root from the same immutable snapshot.
    pub fn workbook_root<'a>(&self, snapshot: &'a impl WorkbookPartStorage) -> Result<Option<&'a semio_s_artifact_stdio_xml::schema::snapshot::XmlNode>, &'static str> {
        if self.phase < 3 { return Ok(None); }
        let index = self.part.part_index().ok_or("workbook part absent")?;
        Ok(Some(snapshot.xml_part_at(index).and_then(WorkbookXmlPart::root_element).ok_or("workbook root absent")?))
    }

    /// 📍 Borrows the held ordered sheet entry from the same immutable snapshot.
    pub fn entry<'a>(&self, snapshot: &'a impl WorkbookPartStorage) -> Result<Option<(usize, &'a str, &'a str)>, &'static str> {
        if self.phase != 3 { return Ok(None); }
        let index = self.part.part_index().ok_or_else(|| "workbook part absent")?;
        let root = snapshot.xml_part_at(index).and_then(WorkbookXmlPart::root_element).ok_or_else(|| "workbook root absent")?;
        self.entries.entry(root)
    }

    /// ➡️ Advances past one held entry after the caller has paid for the transition.
    pub fn acknowledge(&mut self, snapshot: &impl WorkbookPartStorage) -> Result<(), &'static str> {
        if self.entry(snapshot)?.is_none() { return Err("workbook entry absent"); }
        let next = self.acknowledged.checked_add(1).ok_or_else(|| "workbook entry count overflow")?;
        let index = self.part.part_index().ok_or_else(|| "workbook part absent")?;
        let root = snapshot.xml_part_at(index).and_then(WorkbookXmlPart::root_element).ok_or_else(|| "workbook root absent")?;
        self.entries.acknowledge(root, 1)?;
        self.acknowledged = next;
        Ok(())
    }

    /// ⏭ Advances one relationship, normalized path byte, part byte or entry scan unit.
    pub fn advance(&mut self, snapshot: &impl WorkbookPartStorage, path: &mut [u8]) -> Result<(), &'static str> {
        if self.status(snapshot, path)? != WorkbookDiscoveryStep::Progress { return Err("workbook discovery is not ready to advance"); }
        match self.phase {
            0 => { if self.relationship.advance(snapshot.opc_package(), 1).1 { self.phase = 1; } },
            1 => {
                let target = self.relationship.target(snapshot.opc_package()).ok_or_else(|| "workbook relationship missing")?;
                let mut grant = 1;
                if self.target.advance(b"", target, path, &mut grant) { self.phase = 2; }
            },
            2 => {
                let range = self.target.result_range(path.len()).ok_or_else(|| "workbook path incomplete")?;
                if self.part.advance(snapshot, &path[range], 1).1 {
                    if self.part.part_index().is_none() { return Err("workbook part missing"); }
                    self.phase = 3;
                }
            },
            3 => {
                let index = self.part.part_index().ok_or_else(|| "workbook part absent")?;
                let root = snapshot.xml_part_at(index).and_then(WorkbookXmlPart::root_element).ok_or_else(|| "workbook root absent")?;
                let (_, status) = self.entries.advance(root, 1)?;
                if status == WorkbookEntryStatus::Complete { self.phase = 4; }
            },
            _ => return Err("workbook source state invalid"),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_stdio_xml::{schema::snapshot::XmlNode, standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text};
    use semio_s_artifact_stdio_zip_opc::opc::{OpcPackage, OpcRelationship, OpcTargetMode, REL_TYPE_OFFICE_DOCUMENT};
    use semio_s_artifact_stdio_xlsx_base_vocabulary::{REL_TYPE_OFFICE_DOCUMENT_STRICT, SML_NS, SML_NS_STRICT};

    struct Part { path: String, root: XmlNode }
    impl WorkbookXmlPart for Part {
        fn part_path(&self) -> &str { &self.path }
        fn root_element(&self) -> Option<&XmlNode> { Some(&self.root) }
    }
    struct Snapshot { opc: OpcPackage, part: Part }
    impl WorkbookPartStorage for Snapshot {
        type Part = Part;
        fn opc_package(&self) -> &OpcPackage { &self.opc }
        fn xml_part_at(&self, index: usize) -> Option<&Part> { (index == 0).then_some(&self.part) }
    }
    #[test]
    fn original_workbook_path_and_entries_match_neutral_fixture() {
        let rows: Vec<_> = include_str!("🧪️tests/🔬️discovery/sheets.tsv").lines().map(|line| { let v: Vec<_> = line.split('\t').collect(); (v[0].parse::<usize>().unwrap(), v[1], v[2]) }).collect();
        for (namespace, relationship) in [(SML_NS, REL_TYPE_OFFICE_DOCUMENT), (SML_NS_STRICT, REL_TYPE_OFFICE_DOCUMENT_STRICT)] {
            let xml = format!("<workbook xmlns=\"{namespace}\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"><sheets><sheet name=\"{}\" r:id=\"{}\"/><other/><sheet name=\"{}\" r:id=\"{}\"/></sheets></workbook>", rows[0].1, rows[0].2, rows[1].1, rows[1].2);
            let root = xml_document_from_text(&xml).unwrap().root.unwrap();
            let mut opc = OpcPackage::empty();
            opc.relationships.replace_owner(String::new(), vec![OpcRelationship { id: "rRoot".into(), rel_type: relationship.into(), target: "xl/workbook.xml".into(), target_mode: OpcTargetMode::Internal }]);
            let snapshot = Snapshot { opc, part: Part { path: "xl/workbook.xml".into(), root } };
            let mut cursor = WorkbookDiscoveryCursor::default(); let mut path = vec![0; 1]; let mut actual = Vec::new(); let mut resized = false;
            for _ in 0..100_000 {
                match cursor.status(&snapshot, &path).unwrap() {
                    WorkbookDiscoveryStep::Progress => cursor.advance(&snapshot, &mut path).unwrap(),
                    WorkbookDiscoveryStep::NeedPathBytes(required) => { assert!(required > path.len()); path.resize(required, 0); resized = true; },
                    WorkbookDiscoveryStep::Entry => { let (index, name, id) = cursor.entry(&snapshot).unwrap().unwrap(); actual.push((index, name.to_owned(), id.to_owned())); assert_eq!(cursor.status(&snapshot, &path).unwrap(), WorkbookDiscoveryStep::Entry); cursor.acknowledge(&snapshot).unwrap(); },
                    WorkbookDiscoveryStep::Complete => break,
                }
            }
            assert!(resized && cursor.is_complete()); assert_eq!(cursor.acknowledged(), rows.len()); assert_eq!(cursor.workbook_path(&path).unwrap(), Some(&b"xl/workbook.xml"[..]));
            assert_eq!(actual, rows.iter().map(|(index,name,id)| (*index, (*name).to_owned(), (*id).to_owned())).collect::<Vec<_>>());
        }
    }
}
