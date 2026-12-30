//! 🌲️ Document entity rows and their canonical interaction addresses.

use semio_framework_value::DslValue;
use semio_s_plugin_norm_app_surface_foundation::list_element_path;

/// 🌲️ One entity of a collection.
#[derive(Clone, Debug)]
pub struct EntityRow<'a> {
    pub path: String,
    pub id: String,
    pub title: String,
    pub index: usize,
    pub value: &'a DslValue,
}
fn string_field<'a>(value: &'a DslValue, key: &str) -> Option<&'a str> {
    match value.get(key) {
        Some(DslValue::String(raw)) if !raw.is_empty() => Some(raw.as_str()),
        _ => None,
    }
}

/// 🆔️ The entity's `id`, empty when it has none.
pub fn entity_id(value: &DslValue) -> String {
    string_field(value, "id").unwrap_or_default().to_string()
}

/// 🏷️ `id — name` when both exist, else whichever exists, else the position.
pub fn entity_title(value: &DslValue, index: usize) -> String {
    let id = string_field(value, "id");
    let name = string_field(value, "name").or_else(|| string_field(value, "label")).or_else(|| string_field(value, "title"));
    match (id, name) {
        (Some(id), Some(name)) if id != name => format!("{id} — {name}"),
        (Some(id), _) => id.to_string(),
        (None, Some(name)) => name.to_string(),
        (None, None) => format!("#{}", index + 1),
    }
}

/// 🔎️ Case-insensitive match of every blank-separated filter word against the haystack; an empty filter admits all.
pub fn filter_matches(filter: &str, haystack: &str) -> bool {
    let haystack = haystack.to_lowercase();
    filter.split_whitespace().all(|word| haystack.contains(&word.to_lowercase()))
}

/// 🌲️ The rows of a collection that pass the filter, in document order.
pub fn collection_rows<'a>(path: &str, items: &'a [DslValue], filter: &str) -> Vec<EntityRow<'a>> {
    items
        .iter()
        .enumerate()
        .map(|(index, value)| EntityRow { path: list_element_path(path, value, index), id: entity_id(value), title: entity_title(value, index), index, value })
        .filter(|row| filter_matches(filter, &format!("{} {}", row.title, row.path)))
        .collect()
}

/// 🌲️ Whether a collection is entity-shaped: empty, or only objects.
pub fn is_entity_collection(items: &[DslValue]) -> bool {
    items.iter().all(|item| matches!(item, DslValue::Object(_)))
}


/// 🌿️ Whether the row stands inside another row (`members[id=b1].actions[id=g]`).
pub fn is_nested(row: &EntityRow<'_>) -> bool {
    row.path.split_once('[').is_some_and(|(_, rest)| rest.contains('['))
}

/// 🎯️ The interaction address of an entity row: `collection/id`, which the selection mirror resolves to the entity id the viewport highlights; a nested row is named by its whole path instead, since the same id may stand in several parents.
pub fn row_address(row: &EntityRow<'_>) -> Option<String> {
    let collection = row.path.split('[').next().unwrap_or_default();
    let name = if is_nested(row) { row.path.as_str() } else { row.id.as_str() };
    (!row.id.is_empty() && !collection.is_empty()).then(|| crate::protocol::wire::encode_scoped_identity(&[collection, name]).ok()).flatten()
}

/// 🌿️ The rows inside `row` at any depth, each with the dotted path of its collection without selectors (`members.actions`).
pub fn nested_rows<'a>(row: &EntityRow<'a>) -> Vec<(String, EntityRow<'a>)> {
    fn walk<'a>(path: &str, collection: &str, value: &'a DslValue, found: &mut Vec<(String, EntityRow<'a>)>) {
        match value {
            DslValue::Object(fields) => fields.iter().for_each(|(name, field)| walk(&format!("{path}.{name}"), &format!("{collection}.{name}"), field, found)),
            DslValue::Array(items) if is_entity_collection(items) => {
                for row in collection_rows(path, items, "") {
                    let (path, value) = (row.path.clone(), row.value);
                    found.push((collection.to_owned(), row));
                    walk(&path, collection, value, found);
                }
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    walk(&row.path, row.path.split('[').next().unwrap_or_default(), row.value, &mut found);
    found
}

