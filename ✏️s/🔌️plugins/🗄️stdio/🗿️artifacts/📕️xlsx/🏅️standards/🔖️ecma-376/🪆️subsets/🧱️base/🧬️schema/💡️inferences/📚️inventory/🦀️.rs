//! 📚️ Read-only SpreadsheetML sheet and shared-string inventories.

#[path = "📐️rectangle-scan/🦀️.rs"]
pub mod rectangle_scan;

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{attribute_index, attribute_value, element_matches, expanded_element_name, namespace_scope, namespace_scope_for, sheet_id, workbook_structure_locked, R_NS, R_NS_STRICT, SML_NS, SML_NS_STRICT};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
use semio_s_artifact_stdio_zip::opc::resolve_relationship_target;

const SPREADSHEETML_NAMESPACES: [&str; 2] = [SML_NS, SML_NS_STRICT];
const OFFICE_RELATIONSHIP_NAMESPACES: [&str; 2] = [R_NS, R_NS_STRICT];

/// 🏷️ Preserves the source element prefix for a new local name.
pub fn qualified_like(parent: &str, local: &str) -> String {
    parent.split_once(':').map_or_else(|| local.into(), |(prefix, _)| format!("{prefix}:{local}"))
}

/// 🌳 Resolves a package XML root by part path.
pub fn part_root<'a>(snapshot: &'a XlsxSnapshot, part_path: &str) -> Result<&'a XmlNode, String> {
    snapshot.xml_part(part_path).and_then(|part| part.document.root.as_ref()).ok_or_else(|| format!("missing XML part {part_path}"))
}

/// 📚️ Resolves the workbook relationship with the established refusal.
pub fn workbook_path(snapshot: &XlsxSnapshot) -> Result<String, String> {
    snapshot
        .opc
        .resolve_relationship("", semio_s_artifact_stdio_zip::opc::REL_TYPE_OFFICE_DOCUMENT)
        .or_else(|| snapshot.opc.resolve_relationship("", semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::REL_TYPE_OFFICE_DOCUMENT_STRICT))
        .ok_or_else(|| "missing workbook relationship".to_string())
}

/// 🔤️ The physical shared-string table and its logical entry positions.
pub struct SharedStrings<'a> {
    pub path: String,
    pub scope: Vec<(String, String)>,
    pub namespace: String,
    pub attrs: &'a [XmlAttr],
    pub children: &'a [XmlNode],
    pub positions: Vec<usize>,
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
/// 🔎️ Inventories the workbook shared-string table.
pub fn shared_strings(snapshot: &XlsxSnapshot) -> Result<SharedStrings<'_>, String> {
    let workbook = workbook_path(snapshot)?;
    let relationship = snapshot.opc.relationships_for(&workbook).iter().find(|relationship| relationship.rel_type.ends_with("/sharedStrings")).ok_or_else(|| "workbook has no shared strings relationship".to_string())?;
    let path = resolve_relationship_target(&workbook, &relationship.target);
    let root = part_root(snapshot, &path).map_err(|_| format!("missing shared strings part {path}"))?;
    let scope = namespace_scope(&[], root);
    let XmlNode::Element { name, attrs, children } = root else { return Err("shared strings part has no element root".into()) };
    let (namespace, local) = expanded_element_name(name, &scope)?;
    if local != "sst" || !SPREADSHEETML_NAMESPACES.contains(&namespace.as_str()) {
        return Err("shared strings root is not a SpreadsheetML sst element".into());
    }
    let mut positions = Vec::new();
    for (position, node) in children.iter().enumerate() {
        if element_matches(node, &namespace_scope(&scope, node), &[namespace.as_str()], "si")? {
            positions.push(position);
        }
    }
    Ok(SharedStrings { path, scope, namespace, attrs, children, positions })
}

/// 🔢️ Every shared-string index a worksheet cell under `node` refers to.
pub fn collect_references(node: &XmlNode, scope: &[(String, String)], namespace: &str, out: &mut Vec<usize>) -> Result<(), String> {
    let node_scope = namespace_scope(scope, node);
    let is_cell = element_matches(node, &node_scope, &[namespace], "c")?;
    let XmlNode::Element { attrs, children, .. } = node else { return Ok(()) };
    if is_cell {
        if attrs.iter().any(|attr| attr.name == "t" && attr.value == "s") {
            for child in children {
                if !element_matches(child, &namespace_scope(&node_scope, child), &[namespace], "v")? {
                    continue;
                }
                let XmlNode::Element { children: values, .. } = child else { continue };
                let text: String = values.iter().filter_map(|value| match value {
                    XmlNode::Text { text } | XmlNode::CData { text } => Some(text.as_str()),
                    _ => None,
                }).collect();
                out.push(text.trim().parse::<usize>().map_err(|_| format!("shared-string cell value {text:?} is not an integer"))?);
            }
        }
        return Ok(());
    }
    for child in children {
        collect_references(child, &node_scope, namespace, out)?;
    }
    Ok(())
}

/// 🔐 Reports the authored workbook structure lock before allowing sheet changes.
pub fn is_workbook_structure_locked(snapshot: &XlsxSnapshot) -> Result<bool, String> {
    let path = workbook_path(snapshot)?;
    workbook_structure_locked(part_root(snapshot, &path)?)
}

/// 📄️ One logical sheet with its physical child position.
pub struct SheetEntry {
    pub physical: usize,
    pub name: String,
    pub sheet_id: Option<u64>,
    pub relationship_id: Option<String>,
}

/// 📚️ The workbook sheet list and its inherited namespace context.
pub struct Sheets<'a> {
    pub workbook_path: String,
    pub sheets_index: usize,
    pub namespace: String,
    pub scope: Vec<(String, String)>,
    pub sheets_name: String,
    pub children: &'a [XmlNode],
    pub entries: Vec<SheetEntry>,
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
/// 🔎️ Inventories workbook sheets in logical order.
pub fn workbook_sheets(snapshot: &XlsxSnapshot) -> Result<Sheets<'_>, String> {
    let workbook_path = workbook_path(snapshot)?;
    let (sheets_index, child, namespace, scope) = workbook_sheet_container(snapshot, &workbook_path)?;
    let XmlNode::Element { name, children, .. } = child else { unreachable!() };
    let mut entries = Vec::new();
    for (physical, sheet) in children.iter().enumerate() {
        let sheet_scope = namespace_scope_for(&scope, sheet);
        if !element_matches(sheet, &sheet_scope, &[namespace.as_str()], "sheet")? {
            continue;
        }
        entries.push(SheetEntry {
            physical,
            name: attribute_value(sheet, &sheet_scope, &[""], "name")?.unwrap_or_default().to_string(),
            sheet_id: attribute_value(sheet, &sheet_scope, &[""], "sheetId")?.map(|value| sheet_id::parse_sheet_id(value).map_err(str::to_string)).transpose()?,
            relationship_id: attribute_value(sheet, &sheet_scope, &OFFICE_RELATIONSHIP_NAMESPACES, "id")?.map(str::to_string),
        });
    }
    Ok(Sheets { workbook_path, sheets_index, namespace, scope, sheets_name: qualified_like(name, "sheet"), children, entries })
}

fn workbook_sheet_container<'a>(snapshot: &'a XlsxSnapshot, workbook_path: &str) -> Result<(usize, &'a XmlNode, String, Vec<(String, String)>), String> {
    let root = part_root(snapshot, workbook_path)?;
    let root_scope = namespace_scope(&[], root);
    let XmlNode::Element { name: root_name, children, .. } = root else { return Err("workbook root is not an element".into()) };
    let (namespace, local) = expanded_element_name(root_name, &root_scope)?;
    if local != "workbook" || !SPREADSHEETML_NAMESPACES.contains(&namespace.as_str()) {
        return Err("workbook root is not a SpreadsheetML workbook element".into());
    }
    for (sheets_index, child) in children.iter().enumerate() {
        let scope = namespace_scope_for(&root_scope, child);
        if !element_matches(child, &scope, &[namespace.as_str()], "sheets")? {
            continue;
        }
        return Ok((sheets_index, child, namespace, scope.into_owned()));
    }
    Err("workbook has no SpreadsheetML sheets element".into())
}

/// 🔏️ Resolves the exact Office relationship ID attribute on an entry in the workbook sheet context.
pub fn sheet_relationship_attribute_index(snapshot: &XlsxSnapshot, workbook_path: &str, entry: &XmlNode) -> Result<Option<usize>, String> {
    let (_, _, _, sheets_scope) = workbook_sheet_container(snapshot, workbook_path)?;
    let entry_scope = namespace_scope_for(&sheets_scope, entry);
    attribute_index(entry, &entry_scope, &OFFICE_RELATIONSHIP_NAMESPACES, "id")
}

pub use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::PackagePartNames;
