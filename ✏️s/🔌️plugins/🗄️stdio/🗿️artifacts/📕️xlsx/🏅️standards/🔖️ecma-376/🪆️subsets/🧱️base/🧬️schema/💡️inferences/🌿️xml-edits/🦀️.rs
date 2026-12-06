//! 🌿️ Sparse XML tree removals and replacements.

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff, snapshot::XlsxSnapshot};
use semio_s_artifact_stdio_xml::schema::{diff::{XmlChildModified, XmlChildrenDiff, XmlDiff, XmlElementDiff, XmlNodeDiff}, snapshot::XmlNode};

fn children_leaf(removed: Vec<usize>, modified: Vec<XmlChildModified>) -> XmlNodeDiff {
    XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(XmlChildrenDiff { removed, modified, added: Vec::new() }) })
}

/// 🧩️ Replaces each named node under a common XML root.
pub fn replacements_leaf(edits: Vec<(&[usize], XmlNode)>) -> XmlNodeDiff {
    modifications_leaf(edits.into_iter().map(|(path, node)| (path, XmlNodeDiff::Replace { node: Some(node) })).collect(), None)
}

/// 🌿️ Removes one child while editing other original nodes in the same sparse tree.
pub fn removal_with_modifications_leaf(path: &[usize], edits: Vec<(&[usize], XmlNodeDiff)>) -> XmlNodeDiff {
    modifications_leaf(edits, Some(path))
}

fn modifications_leaf(mut edits: Vec<(&[usize], XmlNodeDiff)>, removed: Option<&[usize]>) -> XmlNodeDiff {
    if removed.is_none() && edits.len() == 1 && edits[0].0.is_empty() { return edits.pop().expect("single root edit").1; }
    let removal = removed.map(|path| path.split_first().expect("a removed node has a parent"));
    let mut groups: std::collections::BTreeMap<usize, Vec<(&[usize], XmlNodeDiff)>> = std::collections::BTreeMap::new();
    for (path, edit) in edits { if let Some((&index, rest)) = path.split_first() { groups.entry(index).or_default().push((rest, edit)); } }
    let mut removed_child = Vec::new();
    if let Some((&index, tail)) = removal {
        if tail.is_empty() { removed_child.push(index); } else { groups.entry(index).or_default(); }
    }
    let modified = groups.into_iter().map(|(index, edits)| {
        let nested_removal = removal.and_then(|(&target, tail)| (index == target && !tail.is_empty()).then_some(tail));
        XmlChildModified { index, diff: modifications_leaf(edits, nested_removal) }
    }).collect();
    children_leaf(removed_child, modified)
}

/// 📄️ Borrows a patch confined to one existing worksheet document.
pub fn worksheet_document_patch<'a>(diff: &'a XlsxDiff, part: &str) -> Result<&'a XmlDiff, String> {
    let parts = diff.xml_parts.as_ref().ok_or("worksheet edit has no XML parts")?;
    let [change] = parts.modified.as_slice() else { return Err("worksheet edit must modify one XML part".into()) };
    if diff.opc.is_some() || !parts.removed.is_empty() || !parts.inserted.is_empty() || !parts.moved.is_empty() || change.id != part || change.patch.content_type.is_some() {
        return Err("worksheet edit changes the package outside its document".into());
    }
    change.patch.document.as_ref().ok_or_else(|| "worksheet edit has no XML document patch".into())
}

/// 🪞️ Verifies exact reversal of an already staged worksheet without cloning a second workbook.
pub fn worksheet_round_trip_preserves_source(source: &XlsxSnapshot, restored: &XlsxSnapshot, part: &str, forward: &XlsxDiff, redo: &XlsxDiff) -> Result<bool, String> {
    let mut combined = worksheet_document_patch(forward, part)?.clone();
    let reverse = worksheet_document_patch(redo, part)?;
    let before = source.xml_part(part).ok_or("restore source worksheet is missing")?;
    let after = restored.xml_part(part).ok_or("restored worksheet is missing")?;
    reverse.validate_document(&after.document).map_err(|error| error.to_string())?;
    semio_framework_mutation_diff::ColdMutationDiff::absorb(&mut combined, reverse.clone());
    if !combined.preserves_document(&before.document).map_err(|error| error.to_string())? { return Ok(false); }
    source.validate_authority().map_err(|error| error.to_string())?;
    Ok(true)
}
