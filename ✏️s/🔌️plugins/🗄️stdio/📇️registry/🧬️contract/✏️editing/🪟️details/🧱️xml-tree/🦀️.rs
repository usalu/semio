//! 🧱️ Compact presentation of any snapshot field holding an XML node tree (`{kind:"element", name, attrs:[{name,value}], children:[…]}` and `text`/`cdata`/`comment` leaves): one row per element, its attributes and leaf children as direct editable rows, child elements as lazily opened rows. Every control keeps the real JSON-pointer path, so edit rules still receive `/…/children/N/attrs/K/value`; see [`super::detail_node`].

use super::*;
use SnapshotDetailPathSegment::{Index, Key};

const IDENTIFYING_ATTRIBUTES: [&str; 5] = ["name", "r", "id", "Id", "uri"];
const LABEL_ATTRIBUTE_SCAN: usize = 8;
const COPY_ATTRIBUTE_SCAN: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum XmlNodeKind {
    Element,
    Leaf,
}

fn field(path: &[SnapshotDetailPathSegment], name: &str) -> Vec<SnapshotDetailPathSegment> {
    let mut next = path.to_vec();
    next.push(Key(name.into()));
    next
}

fn position(path: &[SnapshotDetailPathSegment], index: usize) -> Vec<SnapshotDetailPathSegment> {
    let mut next = path.to_vec();
    next.push(Index(index));
    next
}

fn string_at<P: SnapshotDetailsProvider + ?Sized>(provider: &P, path: &[SnapshotDetailPathSegment]) -> Option<String> {
    match provider.value(path)? {
        SnapshotDetailValue::String(value) => Some(value),
        _ => None,
    }
}

fn array_len<P: SnapshotDetailsProvider + ?Sized>(provider: &P, path: &[SnapshotDetailPathSegment]) -> Option<usize> {
    matches!(provider.value(path), Some(SnapshotDetailValue::Array)).then(|| provider.child_count(path))
}

pub(super) fn xml_node_kind<P: SnapshotDetailsProvider + ?Sized>(provider: &P, path: &[SnapshotDetailPathSegment]) -> Option<XmlNodeKind> {
    if !matches!(provider.value(path), Some(SnapshotDetailValue::Object)) {
        return None;
    }
    match string_at(provider, &field(path, "kind"))?.as_str() {
        "element" => (string_at(provider, &field(path, "name")).is_some() && array_len(provider, &field(path, "children")).is_some()).then_some(XmlNodeKind::Element),
        "text" | "cdata" | "comment" => string_at(provider, &field(path, "text")).is_some().then_some(XmlNodeKind::Leaf),
        _ => None,
    }
}

fn element_label<P: SnapshotDetailsProvider + ?Sized>(provider: &P, path: &[SnapshotDetailPathSegment], name: &str, attributes: usize) -> String {
    let attrs = field(path, "attrs");
    for index in 0..attributes.min(LABEL_ATTRIBUTE_SCAN) {
        let attribute = position(&attrs, index);
        let (Some(key), Some(value)) = (string_at(provider, &field(&attribute, "name")), string_at(provider, &field(&attribute, "value"))) else { continue };
        if IDENTIFYING_ATTRIBUTES.contains(&key.as_str()) {
            return format!("{name} [{key}={value}]");
        }
    }
    name.to_string()
}

fn value_control<P: SnapshotDetailsProvider + ?Sized>(provider: &P, path: &[SnapshotDetailPathSegment], labels: Labels, controller_id: &str, publication_revision: Option<ui_contract::UiPublicationRevision>) -> UiAssemblyResult<BuiltNode> {
    let value = provider.value(path).ok_or_else(|| error("ui.snapshot-details.value-missing"))?;
    let id = path_id(path);
    let pointer = pointer(path);
    if !path_is_bindable(&pointer) {
        return text_draft(&format!("{id}-source-fallback"), provider.source().ok_or_else(|| error("ui.snapshot-details.unbindable-path-without-source"))?, None, labels, publication_revision);
    }
    if provider.item_capabilities(path).edit {
        scalar_control(&id, &pointer, value, None, &[], false, labels, controller_id, publication_revision)
    } else {
        read_only_value(&format!("{id}-read-only"), value, labels.locale)
    }
}

fn remove_control<P: SnapshotDetailsProvider + ?Sized>(provider: &P, path: &[SnapshotDetailPathSegment], labels: Labels, controller_id: &str) -> Option<UiAssemblyResult<BuiltNode>> {
    let pointer = pointer(path);
    (provider.item_capabilities(path).remove && path_is_bindable(&pointer)).then(|| path_args(&pointer).and_then(|args| button(&format!("{}-remove", path_id(path)), labels.remove, "trash-2", controller_id, REMOVE_SNAPSHOT_VALUE_ACTION_ID, args)))
}

fn row_with<P: SnapshotDetailsProvider + ?Sized>(provider: &P, path: &[SnapshotDetailPathSegment], title: &str, value_path: &[SnapshotDetailPathSegment], labels: Labels, controller_id: &str, windows: &TreeWindows<'_>, publication_revision: Option<ui_contract::UiPublicationRevision>) -> UiAssemblyResult<BuiltNode> {
    let id = path_id(path);
    let mut builder = ui_contract::tree_item(label(title)?).default_open(false).try_id(&id).map_err(|_| error("ui.snapshot-details.item-id"))?;
    let controls = [Some(value_control(provider, value_path, labels, controller_id, publication_revision)), remove_control(provider, path, labels, controller_id)];
    for control in controls.into_iter().flatten() {
        let control = control?;
        charge_fixed_nodes(windows, &id, &control)?;
        builder = builder.try_child(control).map_err(|_| error("ui.snapshot-details.item-controls"))?;
    }
    builder.try_build().map_err(|_| error("ui.snapshot-details.item"))
}

fn attribute_row<P: SnapshotDetailsProvider + ?Sized>(provider: &P, path: &[SnapshotDetailPathSegment], labels: Labels, controller_id: &str, windows: &TreeWindows<'_>, publication_revision: Option<ui_contract::UiPublicationRevision>) -> UiAssemblyResult<BuiltNode> {
    let title = string_at(provider, &field(path, "name")).unwrap_or_else(|| labels.item.to_string());
    row_with(provider, path, &title, &field(path, "value"), labels, controller_id, windows, publication_revision)
}

pub(super) fn leaf_row<P: SnapshotDetailsProvider + ?Sized>(provider: &P, path: &[SnapshotDetailPathSegment], labels: Labels, controller_id: &str, windows: &TreeWindows<'_>, publication_revision: Option<ui_contract::UiPublicationRevision>) -> UiAssemblyResult<BuiltNode> {
    let title = string_at(provider, &field(path, "kind")).unwrap_or_else(|| labels.item.to_string());
    row_with(provider, path, &title, &field(path, "text"), labels, controller_id, windows, publication_revision)
}

fn copy_template<P: SnapshotDetailsProvider + ?Sized>(provider: &P, children: &[SnapshotDetailPathSegment], count: usize) -> Option<(String, DslValue)> {
    let last = (0..count).rev().take(COPY_ATTRIBUTE_SCAN).map(|index| position(children, index)).find(|path| xml_node_kind(provider, path) == Some(XmlNodeKind::Element))?;
    let name = string_at(provider, &field(&last, "name"))?;
    let attrs = field(&last, "attrs");
    let attributes = (0..array_len(provider, &attrs).unwrap_or(0).min(COPY_ATTRIBUTE_SCAN)).filter_map(|index| {
        let attribute = position(&attrs, index);
        Some(DslValue::Object(vec![("name".into(), DslValue::String(string_at(provider, &field(&attribute, "name"))?)), ("value".into(), DslValue::String(string_at(provider, &field(&attribute, "value"))?))]))
    }).collect();
    Some((name.clone(), DslValue::Object(vec![("kind".into(), DslValue::String("element".into())), ("name".into(), DslValue::String(name)), ("attrs".into(), DslValue::Array(attributes)), ("children".into(), DslValue::Array(Vec::new()))])))
}

fn add_section<P: SnapshotDetailsProvider + ?Sized>(provider: &P, path: &[SnapshotDetailPathSegment], id: &str, children_count: usize, attributes: Option<usize>, labels: Labels, controller_id: &str, windows: &TreeWindows<'_>, publication_revision: Option<ui_contract::UiPublicationRevision>) -> UiAssemblyResult<Option<BuiltNode>> {
    let children = field(path, "children");
    let children_pointer = format!("{}/-", pointer(&children));
    if !path_is_bindable(&children_pointer) || !provider.allows_collection_insert(&children) {
        return Ok(None);
    }
    let mut entries: Vec<(String, String, DslValue)> = Vec::new();
    if attributes.is_some() {
        let attrs_pointer = format!("{}/-", pointer(&field(path, "attrs")));
        if path_is_bindable(&attrs_pointer) {
            entries.push((labels.add_attribute.into(), attrs_pointer, DslValue::Object(vec![("name".into(), DslValue::String("name".into())), ("value".into(), DslValue::String(String::new()))])));
        }
    }
    entries.push((labels.add_element.into(), children_pointer.clone(), DslValue::Object(vec![("kind".into(), DslValue::String("element".into())), ("name".into(), DslValue::String("element".into())), ("attrs".into(), DslValue::Array(Vec::new())), ("children".into(), DslValue::Array(Vec::new()))])));
    entries.push((labels.add_text.into(), children_pointer.clone(), DslValue::Object(vec![("kind".into(), DslValue::String("text".into())), ("text".into(), DslValue::String(String::new()))])));
    if let Some((name, template)) = copy_template(provider, &children, children_count) {
        entries.push((format!("{} {name}", labels.add_copy_of), children_pointer, template));
    }
    let section = tree_window_indexed_section(windows, &format!("{id}-xml-add"), label(labels.add)?, false, entries.len(), |index| {
        let (title, insert_path, template) = &entries[index];
        template_control(&format!("{id}-xml-add-{index}"), title, insert_path, template.clone(), true, labels, controller_id, publication_revision)
    })?;
    Ok(Some(section))
}

pub(super) fn element_node<P: SnapshotDetailsProvider + ?Sized>(provider: &P, path: &[SnapshotDetailPathSegment], labels: Labels, controller_id: &str, windows: &TreeWindows<'_>, publication_revision: Option<ui_contract::UiPublicationRevision>) -> UiAssemblyResult<BuiltNode> {
    let id = path_id(path);
    let attrs = field(path, "attrs");
    let children = field(path, "children");
    let attributes = array_len(provider, &attrs);
    let attribute_count = attributes.unwrap_or(0);
    let children_count = provider.child_count(&children);
    let name = string_at(provider, &field(path, "name")).unwrap_or_default();
    let title = element_label(provider, path, &name, attribute_count);
    let mut builder = ui_contract::tree_item(label(&title)?).default_open(false).try_id(&id).map_err(|_| error("ui.snapshot-details.item-id"))?;
    let mut reserve = 0;
    if windows.is_open(&id, false) {
        let name_path = field(path, "name");
        let controls = [Some(value_control(provider, &name_path, labels, controller_id, publication_revision)), remove_control(provider, path, labels, controller_id)];
        let group = control_group(&format!("{id}-controls"), controls.into_iter().flatten())?;
        charge_fixed_nodes(windows, &id, &group)?;
        reserve = TreeWindows::chrome_items(&group)?;
        builder = builder.try_child(group).map_err(|_| error("ui.snapshot-details.item-controls"))?;
        if provider.item_capabilities(path).edit {
            if let Some(section) = windows.within(&id, || add_section(provider, path, &id, children_count, attributes, labels, controller_id, windows, publication_revision))? {
                let column = ui::column().try_id(format!("{id}-xml-controls")).map_err(|_| error("ui.snapshot-details.xml-controls-id"))?.try_child(section).map_err(|_| error("ui.snapshot-details.xml-add"))?.try_build().map_err(|_| error("ui.snapshot-details.xml-controls"))?;
                builder = builder.try_child(column).map_err(|_| error("ui.snapshot-details.xml-add"))?;
            }
        }
    }
    windows.with_row_reserve(reserve, || {
        tree_window_indexed_item(windows, builder, &id, false, attribute_count + children_count, |index| {
            if index < attribute_count {
                return attribute_row(provider, &position(&attrs, index), labels, controller_id, windows, publication_revision);
            }
            let child = position(&children, index - attribute_count);
            match xml_node_kind(provider, &child) {
                Some(XmlNodeKind::Element) => element_node(provider, &child, labels, controller_id, windows, publication_revision),
                Some(XmlNodeKind::Leaf) => leaf_row(provider, &child, labels, controller_id, windows, publication_revision),
                None => detail_node(provider, &child, &format!("{} {}", labels.item, index - attribute_count + 1), None, Some((index - attribute_count, children_count)), labels, controller_id, windows, publication_revision),
            }
        })
    })
}
