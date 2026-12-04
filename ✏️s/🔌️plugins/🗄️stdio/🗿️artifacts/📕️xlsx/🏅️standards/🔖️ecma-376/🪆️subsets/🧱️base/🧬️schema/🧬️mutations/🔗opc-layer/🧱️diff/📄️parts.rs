//! 🧩️ XML part and content-type diffs.

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema as xlsx_model;
use xlsx_model::{diff::XlsxDiff, snapshot::XlsxSnapshot};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_s_artifact_stdio_zip::opc::diff::{OpcContentTypeEntriesDelta, OpcContentTypePatch, OpcContentTypeRow, OpcContentTypesDiff, OpcDiff};

/// 🌳 The XML diff that rewrites every attribute value equal to a member of `from` into `to` anywhere under `node` -- a namespace declaration is an
/// ordinary attribute, so one walk covers `xmlns`, `xmlns:r` and whatever prefixed alias a package uses. `None` when nothing under `node` declares one of `from`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn retarget_attribute_values_diff(node: &XmlNode, from: &[&str], to: &str) -> Option<semio_s_artifact_stdio_xml::schema::diff::XmlNodeDiff> {
    use semio_s_artifact_stdio_xml::schema::diff::{XmlAttrModified, XmlAttributesDiff, XmlChildModified, XmlChildrenDiff, XmlElementDiff, XmlNodeDiff};
    let XmlNode::Element { attrs, children, .. } = node else { return None };
    let modified: Vec<XmlAttrModified> = attrs.iter().filter(|attr| from.contains(&attr.value.as_str()) && attr.value != to).map(|attr| XmlAttrModified { name: attr.name.clone(), value: to.to_string() }).collect();
    let attributes = (!modified.is_empty()).then(|| XmlAttributesDiff { order: attrs.iter().map(|attr| attr.name.clone()).collect(), removed: Vec::new(), modified, added: Vec::new() });
    let nested: Vec<XmlChildModified> = children.iter().enumerate().filter_map(|(index, child)| retarget_attribute_values_diff(child, from, to).map(|diff| XmlChildModified { index, diff })).collect();
    let children = (!nested.is_empty()).then(|| XmlChildrenDiff { removed: Vec::new(), modified: nested, added: Vec::new() });
    (attributes.is_some() || children.is_some()).then(|| XmlNodeDiff::Element(XmlElementDiff { name: None, attributes, children }))
}

/// 🌿️ The attribute edit that sets (`Some`) or removes (`None`) attribute `name` on the ROOT element of `document`; `None` when nothing changes.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn root_attribute_diff(document: &semio_s_artifact_stdio_xml::schema::snapshot::XmlDocument, name: &str, value: Option<&str>) -> Option<semio_s_artifact_stdio_xml::schema::diff::XmlNodeDiff> {
    use semio_s_artifact_stdio_xml::schema::diff::{XmlAttrAdded, XmlAttrModified, XmlAttributesDiff, XmlElementDiff, XmlNodeDiff};
    let Some(XmlNode::Element { attrs, .. }) = document.root.as_ref() else { return None };
    let existing = attrs.iter().find(|attr| attr.name == name);
    let mut order: Vec<String> = attrs.iter().map(|attr| attr.name.clone()).collect();
    let attributes = match (existing, value) {
        (Some(attr), Some(value)) if attr.value != value => XmlAttributesDiff { order, modified: vec![XmlAttrModified { name: name.into(), value: value.into() }], ..Default::default() },
        (None, Some(value)) => {
            order.push(name.to_string());
            XmlAttributesDiff { order, added: vec![XmlAttrAdded { name: name.into(), value: value.into() }], ..Default::default() }
        }
        (Some(_), None) => {
            order.retain(|attr| attr != name);
            XmlAttributesDiff { order, removed: vec![name.into()], ..Default::default() }
        }
        _ => return None,
    };
    Some(XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: Some(attributes), children: None }))
}

/// 🧩️ The diff that adds XML part `path` of `content_type` with `document` at `index` (appended when `None`), together with its content-type override at
/// `override_index` (appended when `None`). `None` when a part of that name already exists.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn insert_xml_part_diff(base: &XlsxSnapshot, path: &str, content_type: &str, document: &semio_s_artifact_stdio_xml::schema::snapshot::XmlDocument, index: Option<usize>, override_index: Option<usize>) -> Option<XlsxDiff> {
    use xlsx_model::diff::XlsxXmlPartsDelta;
    use semio_s_artifact_stdio_contract::list_delta::insertion_index;
    let key = path.trim_start_matches('/');
    if base.xml_part(key).is_some() || base.opc.part(key).is_some() {
        return None;
    }
    let name = format!("/{key}");
    let list = &base.opc.content_types.overrides;
    let overrides = match list.iter().position(|(existing, _)| *existing == name) {
        Some(at) => (list[at].1 != content_type).then(|| OpcContentTypeEntriesDelta::modification(&name, OpcContentTypePatch { content_type: Some(content_type.to_string()) })),
        None => Some(OpcContentTypeEntriesDelta::insertion(insertion_index(list.len(), override_index), OpcContentTypeRow { name, content_type: content_type.to_string() })),
    };
    Some(XlsxDiff {
        opc: overrides.map(|overrides| OpcDiff { content_types: Some(OpcContentTypesDiff { defaults: None, overrides: Some(overrides) }), ..Default::default() }),
        xml_parts: Some(XlsxXmlPartsDelta::insertion(insertion_index(base.xml_parts.len(), index), xlsx_model::snapshot::XlsxXmlPart { path: key.to_string(), content_type: content_type.to_string(), document: document.clone() })),
    })
}

/// 🧩️ The diff that removes XML part `path` and its content-type override; `None` when no such part exists.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn remove_xml_part_diff(base: &XlsxSnapshot, path: &str) -> Option<XlsxDiff> {
    use xlsx_model::diff::XlsxXmlPartsDelta;
    let key = path.trim_start_matches('/');
    let at = base.xml_parts.iter().position(|part| part.path == key)?;
    let name = format!("/{key}");
    let overrides = &base.opc.content_types.overrides;
    let content_types = overrides.iter().position(|(existing, _)| *existing == name).map(|position| OpcContentTypesDiff { defaults: None, overrides: Some(OpcContentTypeEntriesDelta::removal_by_id(name.clone(), position)) });
    Some(XlsxDiff { opc: content_types.map(|content_types| OpcDiff { content_types: Some(content_types), ..Default::default() }), xml_parts: Some(XlsxXmlPartsDelta::removal_by_id(key, at)) })
}

/// 🧩️ The diff that retypes XML part `path`: the part's own `content_type` and its content-type override move together. Without `override_index` a type the extension
/// default already yields needs no explicit override and drops a differing one; with it an explicit override is always written at that position. Empty when the part is
/// absent or already carries `content_type` in both places.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn retype_xml_part_diff(base: &XlsxSnapshot, path: &str, content_type: &str, override_index: Option<usize>) -> XlsxDiff {
    use xlsx_model::diff::XlsxXmlPartDiff;
    use xlsx_model::diff::XlsxXmlPartsDelta;
    use semio_s_artifact_stdio_contract::list_delta::insertion_index;
    let Some(part) = base.xml_part(path) else { return XlsxDiff::default() };
    let name = format!("/{}", path.trim_start_matches('/'));
    let default = path.rsplit('.').next().and_then(|extension| base.opc.content_types.defaults.iter().find(|(existing, _)| existing.eq_ignore_ascii_case(extension))).map(|(_, value)| value.as_str());
    let list = &base.opc.content_types.overrides;
    let overrides = match list.iter().position(|(existing, _)| *existing == name) {
        Some(at) if list[at].1 == content_type => None,
        Some(at) if override_index.is_none() && default == Some(content_type) => Some(OpcContentTypeEntriesDelta::removal_by_id(name, at)),
        Some(_) => Some(OpcContentTypeEntriesDelta::modification(&name, OpcContentTypePatch { content_type: Some(content_type.to_string()) })),
        None if override_index.is_none() && default == Some(content_type) => None,
        None => Some(OpcContentTypeEntriesDelta::insertion(insertion_index(list.len(), override_index), OpcContentTypeRow { name, content_type: content_type.to_string() })),
    };
    let retyped = (part.content_type != content_type).then(|| XlsxXmlPartsDelta::modification(&part.path, XlsxXmlPartDiff { content_type: Some(content_type.to_string()), document: None }));
    XlsxDiff { opc: overrides.map(|overrides| OpcDiff { content_types: Some(OpcContentTypesDiff { defaults: None, overrides: Some(overrides) }), ..Default::default() }), xml_parts: retyped }
}

/// 🧭️ Where XML part `path` and its explicit content-type override sit in their lists: `(part index, override index)`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn xml_part_positions(base: &XlsxSnapshot, path: &str) -> Option<(usize, Option<usize>)> {
    let key = path.trim_start_matches('/');
    let part = base.xml_parts.iter().position(|part| part.path == key)?;
    let name = format!("/{key}");
    Some((part, base.opc.content_types.overrides.iter().position(|(existing, _)| *existing == name)))
}
