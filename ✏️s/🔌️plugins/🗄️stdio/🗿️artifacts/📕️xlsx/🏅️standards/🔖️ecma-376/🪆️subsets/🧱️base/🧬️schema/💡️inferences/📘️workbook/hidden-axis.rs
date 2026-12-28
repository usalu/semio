//! 👁️ Sparse worksheet axis visibility and index mapping.

use super::*;

/// 📏 A zero-based half-open physical interval whose visibility differs from the axis default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VisibilityInterval { pub start: u32, pub end: u32, pub hidden: bool }

/// 🧭 Sparse visibility metadata for one bounded physical worksheet axis.
#[derive(Clone, Debug)]
pub struct WorksheetVisibility { extent: u32, default_hidden: bool, intervals: Vec<VisibilityInterval>, prefix_visible: Vec<u32> }

impl WorksheetVisibility {
    /// 🧱 Constructs a checked axis from disjoint physical intervals.
    pub fn new(extent: u32, default_hidden: bool, mut intervals: Vec<VisibilityInterval>) -> Result<Self, String> {
        intervals.sort_by_key(|value| value.start);
        let mut previous = 0;
        let mut prefix_visible = Vec::with_capacity(intervals.len());
        let mut visible = 0;
        for interval in &intervals {
            if interval.start < previous || interval.start >= interval.end || interval.end > extent { return Err("invalid or overlapping visibility intervals".into()); }
            if !default_hidden { visible += interval.start - previous; }
            prefix_visible.push(visible);
            if !interval.hidden { visible += interval.end - interval.start; }
            previous = interval.end;
        }
        Ok(Self { extent, default_hidden, intervals, prefix_visible })
    }

    /// 📊 Counts visible physical positions strictly before the supplied boundary.
    pub fn visible_before(&self, boundary: u32) -> u32 {
        let boundary = boundary.min(self.extent);
        let i = self.intervals.partition_point(|entry| entry.start < boundary);
        if i == 0 { return if self.default_hidden { 0 } else { boundary }; }
        let entry = &self.intervals[i - 1];
        let inside = boundary.min(entry.end) - entry.start;
        self.prefix_visible[i - 1] + if entry.hidden { 0 } else { inside } + if !self.default_hidden { boundary.saturating_sub(entry.end) } else { 0 }
    }

    /// 🔢 Returns the number of visible physical positions.
    pub fn visible_count(&self) -> u32 { self.visible_before(self.extent) }

    /// 👁️ Reports whether a physical position is visible.
    pub fn is_visible(&self, position: u32) -> bool {
        if position >= self.extent { return false; }
        let i = self.intervals.partition_point(|entry| entry.start <= position);
        !if i > 0 && position < self.intervals[i - 1].end { self.intervals[i - 1].hidden } else { self.default_hidden }
    }

    /// 🔁 Maps a visible ordinal to its physical zero-based position.
    pub fn physical_at(&self, ordinal: u32) -> Option<u32> {
        if ordinal >= self.visible_count() { return None; }
        let (mut low, mut high) = (0, self.extent);
        while low < high { let mid = low + (high - low) / 2; if self.visible_before(mid + 1) <= ordinal { low = mid + 1; } else { high = mid; } }
        Some(low)
    }

    /// 🔁 Maps a visible physical position to its ordinal.
    pub fn visible_at(&self, position: u32) -> Option<u32> { self.is_visible(position).then(|| self.visible_before(position)) }
}

fn boolean(node: &XmlNode, scope: &[(String, String)], name: &str) -> Result<Option<bool>, String> {
    match attribute_value(node, scope, &[""], name)?.map(str::trim) {
        None => Ok(None), Some("1" | "true") => Ok(Some(true)), Some("0" | "false") => Ok(Some(false)), _ => Err(format!("invalid {name} visibility flag")),
    }
}

/// 🧮 Projects authored hidden row and column intervals without expanding the worksheet grid.
pub fn worksheet_visibility(root: &XmlNode, rows: u32, columns: u32) -> Result<(WorksheetVisibility, WorksheetVisibility), String> {
    if rows > XLSX_MAX_ROW || columns > XLSX_MAX_COLUMN + 1 { return Err("worksheet visibility extent is invalid".into()); }
    let XmlNode::Element { name, children, .. } = root else { return Err("worksheet root is not an element".into()); };
    let scope = namespace_scope(&[], root);
    let (namespace, local) = expanded_element_name(name, &scope)?;
    if local != "worksheet" || !matches!(namespace.as_str(), SML_NS | SML_NS_STRICT) { return Err("invalid worksheet namespace".into()); }
    let mut default_hidden = false;
    let mut format_seen = false;
    let mut row_intervals = Vec::new();
    let mut column_intervals = Vec::new();
    let mut data_seen = false;
    for child in children {
        let child_scope = namespace_scope_for(&scope, child);
        if element_matches(child, &child_scope, &[&namespace], "sheetFormatPr")? {
            if format_seen { return Err("duplicate sheetFormatPr".into()); }
            format_seen = true; default_hidden = boolean(child, &child_scope, "zeroHeight")?.unwrap_or(false);
        } else if element_matches(child, &child_scope, &[&namespace], "sheetData")? {
            if data_seen { return Err("duplicate sheetData".into()); }
            data_seen = true;
            let XmlNode::Element { children: nodes, .. } = child else { unreachable!() };
            for row in positioned_worksheet_children(nodes, &child_scope, &namespace, WorksheetAxis::Rows) {
                let row = row?; let position = row.position - 1;
                if position < rows { if let Some(hidden) = boolean(row.node, &row.scope, "hidden")? { row_intervals.push(VisibilityInterval { start: position, end: position + 1, hidden }); } }
            }
        } else if element_matches(child, &child_scope, &[&namespace], "cols")? {
            let XmlNode::Element { children: nodes, .. } = child else { unreachable!() };
            for node in nodes {
                let node_scope = namespace_scope_for(&child_scope, node);
                if !element_matches(node, &node_scope, &[&namespace], "col")? { continue; }
                let parse = |name| -> Result<u32, String> { attribute_value(node, &node_scope, &[""], name)?.ok_or_else(|| format!("missing column {name}"))?.parse().map_err(|_| format!("invalid column {name}")) };
                let (first, last) = (parse("min")?, parse("max")?);
                if first == 0 || last < first || last > XLSX_MAX_COLUMN + 1 { return Err("invalid column visibility interval".into()); }
                if let Some(hidden) = boolean(node, &node_scope, "hidden")? { if first <= columns { column_intervals.push(VisibilityInterval { start: first - 1, end: last.min(columns), hidden }); } }
            }
        }
    }
    Ok((WorksheetVisibility::new(rows, default_hidden, row_intervals)?, WorksheetVisibility::new(columns, false, column_intervals)?))
}

#[cfg(test)]
#[path = "hidden-axis-test.rs"]
mod tests;
