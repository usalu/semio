//! 📄 Resolves one discovered workbook sheet relationship into a worksheet XML part.
use super::*;
use semio_s_artifact_stdio_zip::opc::RelationshipTargetCursor;

/// 🚦 The path buffer is caller-owned, initialized and retained across turns.
#[derive(Debug, PartialEq, Eq)]
pub enum WorksheetDiscoveryStatus { Progress, NeedPathBytes(usize), Complete { part_index: usize } }

/// 🧭 Reborrows the same snapshot, normalized workbook path, relationship ID and output buffer.
#[derive(Default)]
pub struct WorksheetDiscoveryCursor {
    phase: u8,
    relationship: WorksheetRelationshipCursor,
    target: RelationshipTargetCursor,
    part: WorksheetPartCursor,
    name: WorksheetQualifiedNameCursor,
    namespace: WorksheetNamespaceCursor,
}

impl WorksheetDiscoveryCursor {
    /// 🔗 Borrows the normalized worksheet target after its resolution completes.
    pub fn worksheet_path<'a>(&self, path: &'a [u8]) -> Option<&'a [u8]> { path.get(self.target.result_range(path.len())?) }
    fn root<'a>(&self, snapshot: &'a XlsxSnapshot) -> Result<&'a XmlNode, &'static str> {
        snapshot.xml_parts.get(self.part.part_index().ok_or("worksheet part missing")?).and_then(|part| part.document.root.as_ref()).ok_or("worksheet root missing")
    }
    /// ⏭ Performs at most one unit with no allocation or retained snapshot reference.
    pub fn advance(&mut self, snapshot: &XlsxSnapshot, workbook_path: &[u8], id: &str, path: &mut [u8], fuel: usize) -> Result<(usize, WorksheetDiscoveryStatus), &'static str> {
        use WorksheetDiscoveryStatus as S;
        if self.phase == 5 { return Ok((0, S::Complete { part_index: self.part.part_index().ok_or("worksheet part missing")? })); }
        if fuel == 0 { return Ok((0, S::Progress)); }
        match self.phase {
            0 => {
                let (_, done) = self.relationship.advance(&snapshot.opc, workbook_path, id, 1);
                if done { self.phase = 1; }
            }
            1 => {
                let target = self.relationship.target(&snapshot.opc).ok_or("worksheet relationship missing")?;
                let required = RelationshipTargetCursor::required_capacity(workbook_path, target);
                if path.len() < required { return Ok((0, S::NeedPathBytes(required))); }
                let mut grant = 1;
                if self.target.advance(workbook_path, target, path, &mut grant) { self.phase = 2; }
            }
            2 => {
                let range = self.target.result_range(path.len()).ok_or("worksheet path missing")?;
                let (_, done) = self.part.advance(snapshot, &path[range], 1);
                if done { self.phase = 3; }
            }
            3 => {
                let XmlNode::Element { name, .. } = self.root(snapshot)? else { return Err("worksheet root is not an element") };
                let (_, done) = self.name.advance(name, 1);
                if done { self.phase = 4; }
            }
            4 => {
                let root = self.root(snapshot)?;
                let XmlNode::Element { name, .. } = root else { return Err("worksheet root is not an element") };
                let (prefix, local) = self.name.parts(name).ok_or("worksheet root name changed")?;
                let (_, done) = self.namespace.advance(&[root], prefix, 1);
                if done {
                    let uri = match self.namespace.namespace(&[root]) { Some(uri) => uri, None if prefix.is_empty() => "", None => return Err("unbound worksheet namespace") };
                    if local != "worksheet" || !SPREADSHEETML_NAMESPACES.contains(&uri) { return Err("invalid worksheet root"); }
                    self.phase = 5;
                    return Ok((1, S::Complete { part_index: self.part.part_index().ok_or("worksheet part missing")? }));
                }
            }
            _ => return Err("invalid worksheet discovery cursor"),
        }
        Ok((1, S::Progress))
    }
}
