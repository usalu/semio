//! 🧬️ Bounded receipt for reversible dynamic-array metadata additions.

#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DynamicMetadataReceipt {
    pub part_path: String,
    pub relationship_id: String,
    pub cm_index: usize,
    pub part_index: Option<usize>,
    pub relationship_index: Option<usize>,
    pub override_index: Option<usize>,
    pub type_index: Option<usize>,
    pub future_index: Option<usize>,
    pub cell_index: Option<usize>,
}

use super::*;

const METADATA_REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/sheetMetadata";
const DYNAMIC_NS: &str = "http://schemas.microsoft.com/office/spreadsheetml/2017/dynamicarray";

fn named_children<'a>(node: &'a XmlNode, scope: &[(String, String)], name: &str) -> Result<Vec<&'a XmlNode>, String> {
    let XmlNode::Element { children, .. } = node else { return Err("metadata element expected".into()) };
    if children.len() > 100_000 { return Err("metadata child limit exceeded".into()); }
    let mut result = Vec::new();
    for child in children {
        let child_scope = namespace_scope(scope, child);
        if element_matches(child, &child_scope, &SPREADSHEETML_NAMESPACES, name)? { result.push(child); }
    }
    Ok(result)
}

fn one_child<'a>(node: &'a XmlNode, scope: &[(String, String)], name: &str) -> Result<&'a XmlNode, String> {
    let matches = named_children(node, scope, name)?;
    if matches.len() != 1 { return Err(format!("metadata requires one {name} element")); }
    Ok(matches[0])
}

fn contains_dynamic(node: &XmlNode, parent: &[(String, String)], depth: usize, in_extension: bool, budget: &mut usize) -> Result<bool, String> {
    *budget = budget.checked_sub(1).ok_or("metadata node limit exceeded")?;
    if depth > 16 { return Err("metadata nesting limit exceeded".into()); }
    let scope = namespace_scope(parent, node);
    if in_extension && element_matches(node, &scope, &[DYNAMIC_NS], "dynamicArrayProperties")? {
        return Ok(matches!(attribute_value(node, &scope, &[""], "fDynamic")?, Some("1" | "true")));
    }
    let in_extension = in_extension || element_matches(node, &scope, &SPREADSHEETML_NAMESPACES, "ext")? && attribute_value(node, &scope, &[""], "uri")?.is_some_and(|uri| uri.eq_ignore_ascii_case("{bdbb8cdc-fa1e-496e-a857-3c3f30c029c3}"));
    let XmlNode::Element { children, .. } = node else { return Ok(false) };
    if children.len() > 100_000 { return Err("metadata child limit exceeded".into()); }
    for child in children { if contains_dynamic(child, &scope, depth + 1, in_extension, budget)? { return Ok(true); } }
    Ok(false)
}

pub(crate) fn dynamic_cell_index(snapshot: &XlsxSnapshot, index: usize) -> Result<bool, String> {
    if index == 0 { return Ok(false); }
    let workbook = workbook_path(snapshot)?;
    let relationships = snapshot.opc.relationships_for(&workbook);
    let metadata: Vec<_> = relationships.iter().filter(|relationship| relationship.rel_type == METADATA_REL || relationship.rel_type == "http://purl.oclc.org/ooxml/officeDocument/relationships/sheetMetadata").collect();
    if metadata.is_empty() { return Ok(false); }
    if metadata.len() != 1 || metadata[0].target_mode != OpcTargetMode::Internal { return Err("invalid sheet metadata relationship".into()); }
    let path = resolve_relationship_target(&workbook, &metadata[0].target);
    let root = part_root(snapshot, &path)?;
    let root_scope = namespace_scope(&[], root);
    if !element_matches(root, &root_scope, &SPREADSHEETML_NAMESPACES, "metadata")? { return Err("invalid sheet metadata root".into()); }
    let types = one_child(root, &root_scope, "metadataTypes")?;
    let type_scope = namespace_scope(&root_scope, types);
    let type_nodes = named_children(types, &type_scope, "metadataType")?;
    let cells = one_child(root, &root_scope, "cellMetadata")?;
    let cell_scope = namespace_scope(&root_scope, cells);
    let books = named_children(cells, &cell_scope, "bk")?;
    let Some(book) = books.get(index - 1) else { return Err("cell metadata index is out of range".into()); };
    let book_scope = namespace_scope(&cell_scope, book);
    let records = named_children(book, &book_scope, "rc")?;
    for record in records {
        let scope = namespace_scope(&book_scope, record);
        let t = attribute_value(record, &scope, &[""], "t")?.ok_or("metadata type index missing")?.parse::<usize>().map_err(|_| "invalid metadata type index")?;
        let v = attribute_value(record, &scope, &[""], "v")?.ok_or("future metadata index missing")?.parse::<usize>().map_err(|_| "invalid future metadata index")?;
        let Some(kind) = t.checked_sub(1).and_then(|n| type_nodes.get(n)) else { return Err("metadata type index out of range".into()) };
        let kind_scope = namespace_scope(&type_scope, kind);
        if attribute_value(kind, &kind_scope, &[""], "name")? != Some("XLDAPR") { continue; }
        let futures = named_children(root, &root_scope, "futureMetadata")?;
        let mut matched = None;
        for future in futures {
            let scope = namespace_scope(&root_scope, future);
            if attribute_value(future, &scope, &[""], "name")? == Some("XLDAPR") {
                if matched.is_some() { return Err("duplicate dynamic future metadata".into()); }
                matched = Some((future, scope));
            }
        }
        let (future, scope) = matched.ok_or("dynamic future metadata missing")?;
        let blocks = named_children(future, &scope, "bk")?;
        let block = blocks.get(v).ok_or("dynamic future metadata index out of range")?;
        if contains_dynamic(block, &scope, 0, false, &mut 100_000)? { return Ok(true); }
    }
    Ok(false)
}

const METADATA_CONTENT: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheetMetadata+xml";

fn element(name: &str, attributes: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element { name: name.into(), attrs: attributes.iter().map(|(name, value)| XmlAttr { name: (*name).into(), value: (*value).into() }).collect(), children }
}

fn new_document() -> semio_s_artifact_stdio_xml::schema::snapshot::XmlDocument {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlDocument;
    let dynamic = element("xda:dynamicArrayProperties", &[("fDynamic", "1"), ("fCollapsed", "0")], vec![]);
    let ext = element("ext", &[("uri", "{bdbb8cdc-fa1e-496e-a857-3c3f30c029c3}")], vec![dynamic]);
    let future = element("futureMetadata", &[("name", "XLDAPR"), ("count", "1")], vec![element("bk", &[], vec![element("extLst", &[], vec![ext])])]);
    let metadata_type = element("metadataType", &[("name", "XLDAPR"), ("minSupportedVersion", "120000"), ("copy", "1"), ("pasteAll", "1"), ("pasteValues", "1"), ("merge", "1"), ("splitFirst", "1"), ("rowColShift", "1"), ("clearFormats", "1"), ("clearComments", "1"), ("assign", "1"), ("coerce", "1"), ("cellMeta", "1")], vec![]);
    let types = element("metadataTypes", &[("count", "1")], vec![metadata_type]);
    let cells = element("cellMetadata", &[("count", "1")], vec![element("bk", &[], vec![element("rc", &[("t", "1"), ("v", "0")], vec![])])]);
    XmlDocument { root: Some(element("metadata", &[("xmlns", SML_NS), ("xmlns:xda", DYNAMIC_NS)], vec![types, future, cells])), ..Default::default() }
}

pub(crate) fn plan_dynamic_metadata(snapshot: &XlsxSnapshot) -> Result<(usize, XlsxDiff, Option<DynamicMetadataReceipt>), String> {
    let workbook = workbook_path(snapshot)?;
    let relationships = snapshot.opc.relationships_for(&workbook);
    let existing: Vec<_> = relationships.iter().filter(|r| r.rel_type == METADATA_REL || r.rel_type == "http://purl.oclc.org/ooxml/officeDocument/relationships/sheetMetadata").collect();
    if existing.len() > 1 { return Err("multiple sheet metadata relationships".into()); }
    if let Some(relationship) = existing.first() {
        if relationship.target_mode != OpcTargetMode::Internal { return Err("external sheet metadata relationship".into()); }
        let path = resolve_relationship_target(&workbook, &relationship.target);
        let root = part_root(snapshot, &path)?;
        let scope = namespace_scope(&[], root);
        let cells = one_child(root, &scope, "cellMetadata")?;
        let cell_scope = namespace_scope(&scope, cells);
        let count = named_children(cells, &cell_scope, "bk")?.len();
        if count > 256 { return Err("metadata reuse scan limit exceeded".into()); }
        for index in 1..=count { if dynamic_cell_index(snapshot, index)? { return Ok((index, XlsxDiff::default(), None)); } }
        return append_dynamic_metadata(snapshot, &path, &relationship.id);
    }
    ensure_unused_cm(snapshot, 1)?;
    if workbook_sheets(snapshot)?.namespace == SML_NS_STRICT { return Err("dynamic metadata creation for strict workbooks is unsupported".into()); }
    let directory = workbook.rsplit_once('/').map_or("", |(directory, _)| directory);
    let mut chosen = None;
    for ordinal in 0..10_000 {
        let name = if ordinal == 0 { "metadata.xml".to_string() } else { format!("metadata{ordinal}.xml") };
        let path = if directory.is_empty() { name.clone() } else { format!("{directory}/{name}") };
        let override_name = format!("/{path}");
        if snapshot.xml_part(&path).is_none() && snapshot.opc.part(&path).is_none() && !snapshot.opc.content_types.overrides.iter().any(|(name, _)| *name == override_name) { chosen = Some((path, name)); break; }
    }
    let (path, target) = chosen.ok_or("no free metadata part path")?;
    let mut taken: Vec<String> = relationships.iter().map(|r| r.id.clone()).collect();
    let relationship_id = fresh_relationship_id(&mut taken);
    let relationship_index = relationships.len();
    let override_index = snapshot.opc.content_types.overrides.len();
    let part_index = snapshot.xml_parts.len();
    let relationship = OpcRelationship { id: relationship_id.clone(), rel_type: METADATA_REL.into(), target, target_mode: OpcTargetMode::Internal };
    let diff = XlsxDiff {
        opc: Some(OpcDiff { content_types: Some(OpcContentTypesDiff { defaults: None, overrides: Some(OpcContentTypeEntriesDelta::insertion(override_index, OpcContentTypeRow { name: format!("/{path}"), content_type: METADATA_CONTENT.into() })) }), relationships: Some(OpcOwnersDelta { modified: vec![OpcOwnerModification { id: workbook, patch: OpcOwnerPatch { relationships: OpcRelationshipsDelta::insertion(relationship_index, relationship) } }], ..Default::default() }), ..Default::default() }),
        xml_parts: Some(XlsxXmlPartsDelta { inserted: vec![XlsxXmlPartInsertion { index: part_index, row: XlsxXmlPart { path: path.clone(), content_type: METADATA_CONTENT.into(), document: new_document() } }], ..Default::default() }),
    };
    Ok((1, diff, Some(DynamicMetadataReceipt { part_path: path, relationship_id, cm_index: 1, part_index: Some(part_index), relationship_index: Some(relationship_index), override_index: Some(override_index), type_index: None, future_index: None, cell_index: None })))
}

pub(crate) fn rollback_dynamic_metadata(snapshot: &XlsxSnapshot, receipt: &DynamicMetadataReceipt) -> Result<XlsxDiff, String> {
    if receipt.part_index.is_none() { return rollback_appended_metadata(snapshot, receipt); }
    if receipt.cm_index != 1 || receipt.type_index.is_some() || receipt.future_index.is_some() || receipt.cell_index.is_some() { return Err("unsupported dynamic metadata receipt".into()); }
    let part_index = receipt.part_index.ok_or("missing metadata part index")?;
    let relationship_index = receipt.relationship_index.ok_or("missing metadata relationship index")?;
    let override_index = receipt.override_index.ok_or("missing metadata content-type index")?;
    let part = snapshot.xml_parts.get(part_index).ok_or("metadata part no longer exists")?;
    if part.path != receipt.part_path || part.content_type != METADATA_CONTENT || part.document != new_document() { return Err("dynamic metadata part changed since insertion".into()); }
    let workbook = workbook_path(snapshot)?;
    let relationships = snapshot.opc.relationships_for(&workbook);
    let relationship = relationships.get(relationship_index).ok_or("metadata relationship no longer exists")?;
    if relationship.id != receipt.relationship_id || relationship.rel_type != METADATA_REL || relationship.target_mode != OpcTargetMode::Internal || resolve_relationship_target(&workbook, &relationship.target) != receipt.part_path { return Err("dynamic metadata relationship changed since insertion".into()); }
    let override_name = format!("/{}", receipt.part_path);
    if snapshot.opc.content_types.overrides.get(override_index) != Some(&(override_name.clone(), METADATA_CONTENT.to_string())) { return Err("dynamic metadata content type changed since insertion".into()); }
    for (owner, group) in snapshot.opc.relationships.groups() {
        for item in group {
            if owner == &workbook && item.id == receipt.relationship_id { continue; }
            if item.target_mode == OpcTargetMode::Internal && resolve_relationship_target(owner, &item.target) == receipt.part_path { return Err("dynamic metadata has another relationship".into()); }
        }
    }
    Ok(XlsxDiff {
        opc: Some(OpcDiff { content_types: Some(OpcContentTypesDiff { defaults: None, overrides: Some(OpcContentTypeEntriesDelta::removal_by_id(override_name, override_index)) }), relationships: Some(OpcOwnersDelta { modified: vec![OpcOwnerModification { id: workbook, patch: OpcOwnerPatch { relationships: OpcRelationshipsDelta::removal_by_id(receipt.relationship_id.clone(), relationship_index) } }], ..Default::default() }), ..Default::default() }),
        xml_parts: Some(XlsxXmlPartsDelta { removed: vec![XlsxXmlPartRemoval { id: receipt.part_path.clone(), index: part_index }], ..Default::default() }),
    })
}

struct MetadataLayout { types: usize, cells: usize, type_count: usize, cell_count: usize }

fn layout(root: &XmlNode) -> Result<MetadataLayout, String> {
    let scope = namespace_scope(&[], root);
    if !element_matches(root, &scope, &SPREADSHEETML_NAMESPACES, "metadata")? { return Err("invalid metadata root".into()); }
    let types = one_child(root, &scope, "metadataTypes")?;
    let cells = one_child(root, &scope, "cellMetadata")?;
    let XmlNode::Element { children, .. } = root else { return Err("invalid metadata root".into()) };
    let types_index = children.iter().position(|node| std::ptr::eq(node, types)).ok_or("metadata type position missing")?;
    let cells_index = children.iter().position(|node| std::ptr::eq(node, cells)).ok_or("metadata cell position missing")?;
    if types_index >= cells_index { return Err("invalid metadata element order".into()); }
    let validate = |node: &XmlNode, name: &str| -> Result<usize, String> {
        let local = namespace_scope(&scope, node);
        let entries = named_children(node, &local, name)?;
        let count = entries.len();
        if count > 10_000 || attribute_value(node, &local, &[""], "count")? != Some(count.to_string().as_str()) { return Err("invalid metadata count".into()); }
        let XmlNode::Element { children, .. } = node else { return Err("invalid metadata list".into()) };
        if children.iter().any(|child| matches!(child, XmlNode::Element { .. }) && !entries.iter().any(|entry| std::ptr::eq(*entry, child))) { return Err("unknown metadata list child".into()); }
        Ok(count)
    };
    Ok(MetadataLayout { types: types_index, cells: cells_index, type_count: validate(types, "metadataType")?, cell_count: validate(cells, "bk")? })
}

fn list_mut(root: &mut XmlNode, index: usize) -> Result<&mut Vec<XmlNode>, String> {
    let XmlNode::Element { children, .. } = root else { return Err("invalid metadata root".into()) };
    let Some(XmlNode::Element { children, .. }) = children.get_mut(index) else { return Err("missing metadata list".into()) };
    Ok(children)
}

fn set_count(root: &mut XmlNode, index: usize, count: usize) -> Result<(), String> {
    let XmlNode::Element { children, .. } = root else { return Err("invalid metadata root".into()) };
    let Some(XmlNode::Element { attrs, .. }) = children.get_mut(index) else { return Err("missing metadata list".into()) };
    let attribute = attrs.iter_mut().find(|attr| attr.name == "count").ok_or("metadata count attribute missing")?;
    attribute.value = count.to_string();
    Ok(())
}

fn appended_nodes(type_index: usize) -> (XmlNode, XmlNode, XmlNode) {
    let ty = element("metadataType", &[("xmlns", SML_NS), ("name", "XLDAPR"), ("minSupportedVersion", "120000"), ("copy", "1"), ("pasteAll", "1"), ("pasteValues", "1"), ("merge", "1"), ("splitFirst", "1"), ("rowColShift", "1"), ("clearFormats", "1"), ("clearComments", "1"), ("assign", "1"), ("coerce", "1"), ("cellMeta", "1")], vec![]);
    let dynamic = element("xda:dynamicArrayProperties", &[("fDynamic", "1"), ("fCollapsed", "0")], vec![]);
    let ext = element("ext", &[("uri", "{bdbb8cdc-fa1e-496e-a857-3c3f30c029c3}")], vec![dynamic]);
    let future = element("futureMetadata", &[("xmlns", SML_NS), ("xmlns:xda", DYNAMIC_NS), ("name", "XLDAPR"), ("count", "1")], vec![element("bk", &[], vec![element("extLst", &[], vec![ext])])]);
    let cell = element("bk", &[("xmlns", SML_NS)], vec![element("rc", &[("t", &type_index.to_string()), ("v", "0")], vec![])]);
    (ty, future, cell)
}

fn append_dynamic_metadata(snapshot: &XlsxSnapshot, path: &str, relationship_id: &str) -> Result<(usize, XlsxDiff, Option<DynamicMetadataReceipt>), String> {
    let root = part_root(snapshot, path)?;
    let info = layout(root)?;
    let scope = namespace_scope(&[], root);
    let types = one_child(root, &scope, "metadataTypes")?;
    let type_scope = namespace_scope(&scope, types);
    for node in named_children(types, &type_scope, "metadataType")? {
        let node_scope = namespace_scope(&type_scope, node);
        if attribute_value(node, &node_scope, &[""], "name")? == Some("XLDAPR") { return Err("existing dynamic metadata type cannot be appended safely".into()); }
    }
    for node in named_children(root, &scope, "futureMetadata")? {
        let node_scope = namespace_scope(&scope, node);
        if attribute_value(node, &node_scope, &[""], "name")? == Some("XLDAPR") { return Err("existing dynamic future metadata cannot be appended safely".into()); }
    }
    if metadata_type_referenced(root, &[], info.type_count + 1, 0, &mut 100_000)? { return Err("new metadata type index is already referenced".into()); }
    ensure_unused_cm(snapshot, info.cell_count + 1)?;
    let mut edited = root.clone();
    let (ty, future, cell) = appended_nodes(info.type_count + 1);
    let type_index = list_mut(&mut edited, info.types)?.len();
    list_mut(&mut edited, info.types)?.push(ty);
    set_count(&mut edited, info.types, info.type_count + 1)?;
    let cell_index = list_mut(&mut edited, info.cells)?.len();
    list_mut(&mut edited, info.cells)?.push(cell);
    set_count(&mut edited, info.cells, info.cell_count + 1)?;
    let XmlNode::Element { children, .. } = &mut edited else { return Err("invalid metadata root".into()) };
    children.insert(info.cells, future);
    let diff = part_diff(path, &[], XmlNodeDiff::Replace { node: Some(edited) });
    let receipt = DynamicMetadataReceipt { part_path: path.into(), relationship_id: relationship_id.into(), cm_index: info.cell_count + 1, part_index: None, relationship_index: None, override_index: None, type_index: Some(type_index), future_index: Some(info.cells), cell_index: Some(cell_index) };
    Ok((receipt.cm_index, diff, Some(receipt)))
}

fn metadata_type_referenced(node: &XmlNode, parent: &[(String, String)], target: usize, depth: usize, budget: &mut usize) -> Result<bool, String> {
    *budget = budget.checked_sub(1).ok_or("metadata scan limit exceeded")?;
    if depth > 16 { return Err("metadata nesting limit exceeded".into()); }
    let scope = namespace_scope(parent, node);
    if element_matches(node, &scope, &SPREADSHEETML_NAMESPACES, "rc")? {
        if let Some(value) = attribute_value(node, &scope, &[""], "t")? {
            if value.parse::<usize>().map_err(|_| "invalid metadata type reference")? == target { return Ok(true); }
        }
    }
    if let XmlNode::Element { children, .. } = node {
        for child in children { if metadata_type_referenced(child, &scope, target, depth + 1, budget)? { return Ok(true); } }
    }
    Ok(false)
}

fn rollback_appended_metadata(snapshot: &XlsxSnapshot, receipt: &DynamicMetadataReceipt) -> Result<XlsxDiff, String> {
    if receipt.relationship_index.is_some() || receipt.override_index.is_some() { return Err("invalid appended metadata receipt".into()); }
    let type_index = receipt.type_index.ok_or("missing metadata type position")?;
    let future_index = receipt.future_index.ok_or("missing future metadata position")?;
    let cell_index = receipt.cell_index.ok_or("missing cell metadata position")?;
    let workbook = workbook_path(snapshot)?;
    let relationship = snapshot.opc.relationships_for(&workbook).iter().find(|r| r.id == receipt.relationship_id).ok_or("metadata relationship missing")?;
    if relationship.target_mode != OpcTargetMode::Internal || !(relationship.rel_type == METADATA_REL || relationship.rel_type == "http://purl.oclc.org/ooxml/officeDocument/relationships/sheetMetadata") || resolve_relationship_target(&workbook, &relationship.target) != receipt.part_path { return Err("metadata relationship changed".into()); }
    let root = part_root(snapshot, &receipt.part_path)?;
    let info = layout(root)?;
    if info.type_count == 0 || info.cell_count != receipt.cm_index || info.cells != future_index + 1 { return Err("metadata insertion positions changed".into()); }
    let (ty, future, cell) = appended_nodes(info.type_count);
    let XmlNode::Element { children, .. } = root else { return Err("invalid metadata root".into()) };
    if children.get(future_index) != Some(&future) { return Err("dynamic future metadata changed".into()); }
    let mut edited = root.clone();
    let types = list_mut(&mut edited, info.types)?;
    if type_index + 1 != types.len() || types.get(type_index) != Some(&ty) { return Err("dynamic metadata type changed".into()); }
    types.remove(type_index);
    set_count(&mut edited, info.types, info.type_count - 1)?;
    let cells = list_mut(&mut edited, info.cells)?;
    if cell_index + 1 != cells.len() || cells.get(cell_index) != Some(&cell) { return Err("dynamic cell metadata changed".into()); }
    cells.remove(cell_index);
    set_count(&mut edited, info.cells, info.cell_count - 1)?;
    let XmlNode::Element { children, .. } = &mut edited else { return Err("invalid metadata root".into()) };
    children.remove(future_index);
    if metadata_type_referenced(&edited, &[], info.type_count, 0, &mut 100_000)? { return Err("dynamic metadata type has another reference".into()); }
    Ok(part_diff(&receipt.part_path, &[], XmlNodeDiff::Replace { node: Some(edited) }))
}

fn ensure_unused_cm(snapshot: &XlsxSnapshot, target: usize) -> Result<(), String> {
    if scan_cm(snapshot, target, None)?.1 { return Err("dynamic metadata is referenced by another cell".into()); }
    Ok(())
}

/// 🔗️ Reports whether cells besides the anchor still use its metadata, so that removing the anchor must keep it.
pub(crate) fn dynamic_metadata_shared(snapshot: &XlsxSnapshot, index: usize, worksheet_part_path: &str, anchor_path: &[usize]) -> Result<bool, String> {
    let (anchored, shared) = scan_cm(snapshot, index, Some((worksheet_part_path, anchor_path)))?;
    if !anchored { return Err("dynamic metadata anchor reference is missing".into()); }
    Ok(shared)
}

fn scan_cm(snapshot: &XlsxSnapshot, target: usize, anchor: Option<(&str, &[usize])>) -> Result<(bool, bool), String> {
    use xlsx_model::vocabulary::visit_worksheet_cells;
    let (mut anchored, mut other) = (false, false);
    let mut budget = 100_000usize;
    for part in &snapshot.xml_parts {
        let Some(root) = part.document.root.as_ref() else { continue };
        let scope = namespace_scope(&[], root);
        if !element_matches(root, &scope, &SPREADSHEETML_NAMESPACES, "worksheet")? { continue; }
        visit_worksheet_cells(root, std::convert::identity, |_| true, |path, _, cell, _| {
            budget = budget.checked_sub(1).ok_or("metadata reference scan limit exceeded")?;
            let Some(cm) = attribute_value(cell.node, &cell.scope, &[""], "cm")? else { return Ok(()) };
            if cm.parse::<usize>().map_err(|_| "invalid cell metadata index")? != target { return Ok(()); }
            if anchor.is_some_and(|(worksheet, anchor)| part.path == worksheet && path == anchor) { anchored = true; } else { other = true; }
            Ok(())
        })?;
    }
    Ok((anchored, other))
}
