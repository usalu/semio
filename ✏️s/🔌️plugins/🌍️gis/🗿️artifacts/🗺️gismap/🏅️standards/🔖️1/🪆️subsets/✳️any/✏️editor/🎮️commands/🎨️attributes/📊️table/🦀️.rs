//! 📊️ The feature table: its stored view and the sorted, filtered page of rows it shows. Law: `../🧪️tests/🧫️fixtures`.

use super::{attribute, Attribute};
use crate::editor::gis2d::geometry::collection_members;
use crate::tile_coordinates::gis_policy::gis_map_attribute_names;
use crate::{GisMapSnapshot, MapFeature};
use std::cmp::Ordering;

/// 📄️ The rows of one page.
pub const TABLE_PAGE_ROWS: usize = 24;
/// 🗂️ The most attribute columns beside name and geometry.
pub const TABLE_ATTRIBUTE_COLUMNS: usize = 4;
/// ✂️ The longest filter text, in characters.
const TABLE_FILTER_CHARS: usize = 120;
/// 🪟️ What one map window's table shows: the filter text, the sort column (`name`, `geometry` or `a:<attribute>`), its
/// direction and the page counted from 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableView {
    pub filter: String,
    pub sort: String,
    pub descending: bool,
    pub page: usize,
}

impl Default for TableView {
    fn default() -> Self {
        Self { filter: String::new(), sort: "name".into(), descending: false, page: 0 }
    }
}

impl TableView {
    /// 📖️ The stored view; anything unreadable is the default.
    pub fn parse(stored: &str) -> Self {
        let stored: serde_json::Value = serde_json::from_str(stored).unwrap_or_default();
        let default = Self::default();
        Self {
            filter: stored["filter"].as_str().map_or(default.filter, str::to_string),
            sort: stored["sort"].as_str().map_or(default.sort, str::to_string),
            descending: stored["descending"].as_bool().unwrap_or_default(),
            page: stored["page"].as_u64().unwrap_or_default() as usize,
        }
    }

    /// 💾️ The stored form, empty for the default view.
    pub fn stored(&self) -> String {
        if *self == Self::default() {
            return String::new();
        }
        serde_json::json!({ "filter": self.filter, "sort": self.sort, "descending": self.descending, "page": self.page }).to_string()
    }

    /// 🔁️ The view after one change; a new filter or order starts at the first page again.
    pub fn changed(mut self, field: &str, value: &str) -> Self {
        match field {
            "filter" => {
                self.filter = value.chars().take(TABLE_FILTER_CHARS).collect();
                self.page = 0;
            }
            "sort" => {
                self.sort = value.to_string();
                self.page = 0;
            }
            "direction" => {
                self.descending = !self.descending;
                self.page = 0;
            }
            "page" => self.page = value.parse().unwrap_or_default(),
            _ => {}
        }
        self
    }
}

/// 🧾️ One row: the feature, its collection, shown name and one value per column.
#[derive(Clone, Debug, PartialEq)]
pub struct TableRow<'a> {
    pub id: &'a str,
    pub collection: &'static str,
    pub name: &'a str,
    pub values: Vec<Option<Attribute>>,
}

/// 📄️ One page of the table: the attribute columns, the rows shown, how many rows match and the page they are of.
#[derive(Clone, Debug, PartialEq)]
pub struct TablePage<'a> {
    pub columns: Vec<String>,
    pub rows: Vec<TableRow<'a>>,
    pub matching: usize,
    pub page: usize,
}

/// 📛️ The caption of a feature: its label, else its name, else its id.
fn caption(feature: &MapFeature) -> &str {
    ["label", "name"].iter().find_map(|key| feature.data.get(key).and_then(semio_framework_value::DslValue::as_str).filter(|text| !text.trim().is_empty())).unwrap_or(&feature.id)
}

/// 📄️ The page `view` shows: rows whose name, id or attributes contain the filter, ordered by the sort column with
/// features lacking it last, ties by id.
pub fn page<'a>(document: &'a GisMapSnapshot, view: &TableView) -> TablePage<'a> {
    let names = gis_map_attribute_names(document);
    let sorted_attribute = view.sort.strip_prefix("a:").filter(|key| names.contains(key));
    let mut columns: Vec<String> = sorted_attribute.into_iter().map(str::to_string).collect();
    columns.extend(names.iter().filter(|name| Some(**name) != sorted_attribute).map(|name| name.to_string()));
    columns.truncate(TABLE_ATTRIBUTE_COLUMNS);
    let wanted = view.filter.trim().to_lowercase();
    let key = |collection: &str, feature: &MapFeature| match view.sort.as_str() {
        "geometry" => Some(Attribute::Text(collection.to_string())),
        _ => sorted_attribute.map_or_else(|| Some(Attribute::Text(caption(feature).to_string())), |name| attribute(feature, name)),
    };
    let mut found: Vec<(Option<Attribute>, &'static str, &'a MapFeature)> = collection_members(document)
        .filter(|(_, feature)| {
            wanted.is_empty() || caption(feature).to_lowercase().contains(&wanted) || feature.id.to_lowercase().contains(&wanted) || names.iter().any(|name| attribute(feature, name).is_some_and(|value| value.text().to_lowercase().contains(&wanted)))
        })
        .map(|(collection, feature)| (key(collection, feature), collection, feature))
        .collect();
    found.sort_by(|(left, _, first), (right, _, second)| {
        let order = match (left, right) {
            (Some(left), Some(right)) => {
                let order = left.order(right);
                if view.descending {
                    order.reverse()
                } else {
                    order
                }
            }
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        };
        order.then_with(|| first.id.cmp(&second.id))
    });
    let matching = found.len();
    let page = view.page.min(matching.saturating_sub(1) / TABLE_PAGE_ROWS);
    let rows = found
        .into_iter()
        .skip(page * TABLE_PAGE_ROWS)
        .take(TABLE_PAGE_ROWS)
        .map(|(_, collection, feature)| TableRow { id: &feature.id, collection, name: caption(feature), values: columns.iter().map(|name| attribute(feature, name)).collect() })
        .collect();
    TablePage { columns, rows, matching, page }
}
