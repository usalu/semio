//! 🎯 Targeted table-cell identity for selection and viewport reveal.

/// 📏️ The fixed width of one table column in logical pixels.
pub const TABLE_COLUMN_WIDTH_PX: f32 = 192.0;
/// 📏️ Stable leading track for authored row headers.
pub const TABLE_ROW_HEADER_WIDTH_PX: f32 = 64.0;

/// 📏 How many authored rows fit alongside the heading and a full scrolling row.
pub fn table_pinned_rows(height: f32, pitch: f32, requested: u32) -> u32 {
    if height <= 0.0 || pitch <= 0.0 { return requested; }
    requested.min(((height / pitch).floor() as u32).saturating_sub(2))
}

/// 🧊 How many authored columns can stay fixed while leaving a whole scrolling column visible.
pub fn table_pinned_columns(width: f32, gutter: f32, requested: u32) -> u32 {
    if width <= 0.0 { return requested; }
    let slots = ((width - gutter) / TABLE_COLUMN_WIDTH_PX).floor() as u32;
    requested.min(slots.saturating_sub(1))
}

#[test]
fn shared_pinned_column_cases() {
    for case in include_str!("../../🧪️tests/🧫️fixtures/📊️table-picks/pinned-columns.tsv").lines().skip(1) {
        let values: Vec<u32> = case.split_whitespace().map(|value| value.parse().unwrap()).collect();
        assert_eq!(table_pinned_columns(values[0] as f32, values[1] as f32, values[2]), values[3], "{case}");
    }
}

#[test]
fn shared_pinned_row_cases() {
    for case in include_str!("../../🧪️tests/🧫️fixtures/📊️table-picks/pinned-rows.tsv").lines().skip(1) {
        let values: Vec<u32> = case.split_whitespace().map(|value| value.parse().unwrap()).collect();
        assert_eq!(table_pinned_rows(values[0] as f32, values[1] as f32, values[2]), values[3], "{case}");
    }
}

/// 🧊 Logical coordinates for a materialized fixed and scrolling table axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableBandAxis { fixed: u32, offset: u32, materialized: u32 }

impl TableBandAxis {
    /// 📐 Validates the fixed count, scrolling offset, materialized count and logical total.
    pub fn new(fixed: u32, offset: u32, materialized: usize, total: u32) -> Option<Self> {
        let materialized = u32::try_from(materialized).ok()?;
        let scrolling = materialized.checked_sub(fixed)?;
        if fixed > offset || offset > total || offset.checked_add(scrolling)? > total { return None; }
        Some(Self { fixed, offset, materialized })
    }

    /// ➡️ Converts a materialized position to its logical coordinate.
    pub fn materialized_to_logical(self, position: u32) -> Option<u32> {
        if position >= self.materialized { return None; }
        if position < self.fixed { Some(position) } else { self.offset.checked_add(position - self.fixed) }
    }

    /// ⬅️ Converts a logical coordinate to its materialized position when present.
    pub fn logical_to_materialized(self, coordinate: u32) -> Option<u32> {
        let position = if coordinate < self.fixed { coordinate } else { self.fixed.checked_add(coordinate.checked_sub(self.offset)?)? };
        (position < self.materialized).then_some(position)
    }
}

/// 🎯 A cell selection carrying its logical position and exact table identity for viewport reveal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableCellPick<'a> {
    pub row: u32,
    pub column: u32,
    pub window: &'a str,
    pub table: &'a str,
    pub scope: &'a str,
}

impl<'a> TableCellPick<'a> {
    /// 🪪 Encodes the table byte length so table and scope may contain arbitrary delimiters.
    pub fn id(&self) -> String {
        format!("table-cell:{}:{}:{}:{}:{}{}{}", self.row, self.column, self.window.len(), self.table.len(), self.window, self.table, self.scope)
    }

    /// 🧭 Only the last pick in a domain can move its owning window.
    pub fn active(ids: &'a [String], window: &str) -> Option<(&'a str, Self)> {
        let id = ids.last()?.as_str();
        let target = Self::parse(id)?;
        (target.window == window).then_some((id, target))
    }

    /// 📖 Parses a canonical UTF-8 table selection without allocation.
    pub fn parse(id: &'a str) -> Option<Self> {
        fn number(text: &str) -> Option<u32> {
            if text.is_empty() || text.len() > 10 || (text.len() > 1 && text.starts_with('0')) || !text.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
            text.parse().ok()
        }
        let mut parts = id.strip_prefix("table-cell:")?.splitn(5, ':');
        let row = number(parts.next()?)?;
        let column = number(parts.next()?)?;
        let window_length = usize::try_from(number(parts.next()?)?).ok()?;
        let table_length = usize::try_from(number(parts.next()?)?).ok()?;
        let body = parts.next()?;
        let window = body.get(..window_length)?;
        let table_end = window_length.checked_add(table_length)?;
        let table = body.get(window_length..table_end)?;
        let scope = body.get(table_end..)?;
        (!window.is_empty() && !table.is_empty() && !scope.is_empty()).then_some(Self { row, column, window, table, scope })
    }
}

#[cfg(test)]
mod table_cell_pick_tests {
    use super::TableCellPick;

    #[test]
    fn targeted_cell_matches_neutral_wire_cases() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/table-cell-pick.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let pick = TableCellPick { row: case["row"].as_u64().unwrap() as u32, column: case["column"].as_u64().unwrap() as u32, window: case["window"].as_str().unwrap(), table: case["table"].as_str().unwrap(), scope: case["scope"].as_str().unwrap() };
            assert_eq!(pick.id(), case["id"].as_str().unwrap());
            assert_eq!(TableCellPick::parse(&pick.id()), Some(pick));
        }
        for case in fixture["selection"].as_array().unwrap() {
            let ids: Vec<_> = case["ids"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect();
            let active = TableCellPick::active(&ids, case["window"].as_str().unwrap());
            assert_eq!(active.map(|(id, _)| id), case["active"].as_str());
        }
        for invalid in fixture["invalid"].as_array().unwrap() { assert_eq!(TableCellPick::parse(invalid.as_str().unwrap()), None); }
    }
}

/// 🔑 Returns the sibling window key for a table's independent column projection.
pub fn table_column_window_key(table_id: &str) -> String { format!("{table_id}.columns") }

const TABLE_PROJECTION_PREFIX: &str = "table-window:";

/// 📐 A viewport request routed to one mounted table window.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WindowTableProjection<'a> {
    pub window: &'a str,
    pub path: &'a str,
}

impl<'a> WindowTableProjection<'a> {
    /// 🔖 Encodes the window and resolved viewport path without reserving any separator in either identifier.
    pub fn key(self) -> String {
        format!("{TABLE_PROJECTION_PREFIX}{}:{}{}", self.window.len(), self.window, self.path)
    }

    /// 🧭 Reads a framed viewport address from a tree-window request key.
    pub fn parse(key: &'a str) -> Option<Self> {
        let (length, rest) = key.strip_prefix(TABLE_PROJECTION_PREFIX)?.split_once(':')?;
        if length.starts_with('0') || !length.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
        let (window, path) = rest.split_at_checked(length.parse().ok()?)?;
        (!window.is_empty() && !path.is_empty()).then_some(Self { window, path })
    }
}
