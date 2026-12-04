//! 🧮 Selects one exact root-child edit from an original XML document patch.
use semio_s_artifact_stdio_xml::schema::{diff::{XmlDiff, XmlNodeDiff},snapshot::XmlNode};

/// 🎯 A single root-child edit; references remain borrowed from the original diff.
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum WorkbookChildDiff<'a> {
    Insert { index: usize, node: &'a XmlNode },
    Replace { index: usize, node: &'a XmlNode },
    Remove { index: usize },
}

/// 🔎 Selects only a single child edit and rejects all other document or root changes.
pub fn single_workbook_child(diff: &XmlDiff) -> Option<WorkbookChildDiff<'_>> {
    if diff.prolog.is_some() || diff.epilog.is_some() || diff.declaration.is_some() || diff.doctype.is_some() { return None; }
    let XmlNodeDiff::Element(root) = diff.root.as_ref()? else { return None; };
    if root.name.is_some() || root.attributes.is_some() { return None; }
    let children = root.children.as_ref()?;
    match (children.added.as_slice(), children.modified.as_slice(), children.removed.as_slice()) {
        ([row], [], []) if matches!(&row.item, XmlNode::Element { .. }) => Some(WorkbookChildDiff::Insert { index: row.index, node: &row.item }),
        ([], [row], []) => match &row.diff {
            XmlNodeDiff::Replace { node: Some(node @ XmlNode::Element { .. }) } => Some(WorkbookChildDiff::Replace { index: row.index, node }),
            _ => None,
        },
        ([], [], [index]) => Some(WorkbookChildDiff::Remove { index: *index }),
        _ => None,
    }
}
