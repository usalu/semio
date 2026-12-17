//! 🌳️ Borrowed worksheet roots at physical XLSX part positions.

use semio_s_artifact_stdio_xml_snapshot_document::snapshot::XmlNode;

/// 📖 Exposes only the XML root at an already selected physical worksheet part.
pub trait WorksheetChildrenStorage {
    fn worksheet_root(&self, part: usize) -> Option<&XmlNode>;
    fn worksheet_root_mut(&mut self, part: usize) -> Option<&mut XmlNode>;
}
