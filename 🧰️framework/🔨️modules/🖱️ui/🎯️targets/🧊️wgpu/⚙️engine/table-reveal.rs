//! 📍 One-shot reveal of a logical cell in a presented table.

use super::{NodeFlags, NodeId, TreeRowMetrics, Ui, UiNode, UiTree};

#[path = "band-reveal.rs"]
mod band_reveal;
use band_reveal::reveal_columns_banded;

/// 🪟 Reports the visible column slice and whether the renderer moved the row viewport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableCellReveal {
    pub columns: Option<(u32, u32)>,
    pub scrolled: bool,
}

impl Ui {
    /// 🔎 Reveals a cell in one exact mounted table and leaves keyboard focus alone.
    pub fn reveal_table_cell(&mut self, domain: &str, target: ui_contract::TableCellPick<'_>) -> Option<TableCellReveal> {
        let ui_contract::TableCellPick { window: window_id, table: table_key, row, column, scope, .. } = target;
        let metrics = TreeRowMetrics::from_theme(&self.theme);
        let window = self.windows.get_mut(window_id).filter(|window| window.closing.is_none() && window.presented_ready)?;
        let reversed = window.presented_router.flow().block == ui_contract::FlowBlock::Up;
        let tree = &mut window.presented_tree;
        let id = table_node(tree, domain, table_key)?;
        let table = semio_ui_wgpu_mounted_layout::document_table(tree, id)?;
        let row_window = table.window.as_ref()?;
        if row >= row_window.total { return None; }
        let fixed_columns = table.frozen_columns.unwrap_or(0);
        let fixed_rows = table.frozen_rows.unwrap_or(0);
        let column_axis = ui_contract::TableBandAxis::new(fixed_columns, table.column_window.as_ref().map_or(fixed_columns, |window| window.offset), table.columns.len(), table.column_window.as_ref().map_or(table.columns.len() as u32, |window| window.total))?;
        let columns = if let Some(window) = &table.column_window {
            Some(reveal_columns_banded(window.total, window.offset, u32::try_from(table.columns.len()).ok()?, fixed_columns, column)?)
        } else {
            if column as usize >= table.columns.len() { return None; }
            None
        };
        let (top, table_height) = match &tree.node(id)?.spec.0 {
            UiNode::Tree(node) => {
                let table_height = semio_ui_wgpu_mounted_layout::retained_tree_height(tree, id, node, &metrics);
                let metrics = metrics.with_presentation(node.presentation);
                let section = node.sections.first()?;
                let row_height = section.window.as_ref().map(|window| semio_ui_wgpu_layout::layout::tree_window_row_extent_px(window.row_extent)).unwrap_or(metrics.row_height);
                let table_rect = tree.absolute_rect(id)?;
                let internal_offset = tree.node(id)?.state.scroll_offset.1;
                let row_top = if reversed { table_rect.y + table_rect.h - internal_offset - metrics.header_height - (row + 1) as f32 * row_height }
                    else { table_rect.y - internal_offset + metrics.header_height + row as f32 * row_height };
                let row_axis = ui_contract::TableBandAxis::new(fixed_rows, row_window.offset, section.items.len(), row_window.total)?;
                let mounted_row = row_axis.logical_to_materialized(row)
                    .and_then(|index| section.items.get(index as usize))
                    .and_then(|item| tree.explicit_child(id, &item.id));
                if let Some(row_id) = mounted_row {
                    if let Some(column_index) = column_axis.logical_to_materialized(column) {
                        if (column_index as usize) < table.columns.len() {
                            let cell = semio_ui_wgpu_mounted_layout::document_table_row(tree, row_id)?
                                .cell_ids.get(column_index as usize)?;
                            if cell.as_str() != scope { return None; }
                        }
                    }
                }
                let actual = mounted_row.and_then(|row| tree.absolute_rect(row));
                (actual.map_or([row_top, row_top + row_height], |rect| [rect.y, rect.y + rect.h]), table_height)
            }
            _ => return None,
        };
        if row < fixed_rows { return Some(TableCellReveal { columns, scrolled: false }); }
        let mut cursor = Some(id);
        let (scroll, frame, maximum) = loop {
            let Some(at) = cursor else { return Some(TableCellReveal { columns, scrolled: false }) };
            let node = tree.node(at)?;
            if node.flags.contains(NodeFlags::SCROLLABLE) {
                let frame = tree.absolute_rect(at)?;
                let height = if at == id { table_height } else {
                    tree.children(at).filter_map(|child| tree.accepted_layout(child))
                        .fold(0.0_f32, |height, child| height.max(child.y + child.height))
                };
                if height > frame.h { break (at, frame, height - frame.h); }
            }
            cursor = node.parent;
        };
        let current = tree.node(scroll)?.state.scroll_offset.1;
        let [item_top, item_bottom] = top;
        let reversed_owner = reversed && scroll == id;
        let next = if reversed_owner {
            -reveal_offset(-current, maximum, [0.0, frame.h], [frame.y + frame.h - item_bottom, frame.y + frame.h - item_top])
        } else {
            reveal_offset(current, maximum, [frame.y, frame.y + frame.h], top)
        };
        let scrolled = next != current;
        if scrolled {
            tree.node_mut(scroll)?.state.scroll_offset.1 = next;
            tree.mark_dirty(scroll, NodeFlags::DIRTY_PAINT);
            window.advance_presented_interaction();
        }
        Some(TableCellReveal { columns, scrolled })
    }
}

fn table_node(tree: &UiTree, domain: &str, table_key: &str) -> Option<NodeId> {
    let document = tree.document()?;
    let mut pending = vec![tree.root?];
    let mut found = None;
    for _ in 0..4 * ui_contract::UI_DOCUMENT_NODES {
        let Some(node) = pending.pop() else { return found };
        let matches = tree.document_id(node).and_then(|id| document.record(id)).is_some_and(|record| {
            record.key.as_str() == table_key
                && matches!(&record.component, ui_contract::Component::Table(table) if table.interaction_domain.as_ref().is_some_and(|value| value.as_str() == domain))
        });
        if matches && found.replace(node).is_some() { return None; }
        pending.extend(tree.children(node));
    }
    pending.is_empty().then_some(found).flatten()
}


fn reveal_columns(total: u32, offset: u32, length: u32, target: u32) -> Option<(u32, u32)> {
    let length = length.min(total);
    if length == 0 || target >= total { return None; }
    let offset = offset.min(total - length);
    let next = if (offset..offset + length).contains(&target) { offset } else { target.saturating_sub(length / 2).min(total - length) };
    Some((next, length))
}

fn reveal_offset(current: f32, maximum: f32, [top, bottom]: [f32; 2], [item_top, item_bottom]: [f32; 2]) -> f32 {
    let delta = if item_top < top || item_bottom - item_top > bottom - top { item_top - top }
        else { (item_bottom - bottom).max(0.0) };
    (current + delta).clamp(0.0, maximum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_columns_do_not_shift_the_scrolling_band() {
        for line in include_str!("band-reveal-fixture.tsv").lines() {
            let fields: Vec<_> = line.split('\t').collect();
            let [id, total, offset, length, fixed, target, expected_offset, expected_length] = fields.as_slice() else { panic!("band fixture") };
            let n = |value: &str| value.parse::<u32>().unwrap();
            let expected = if *expected_offset == "-" { None } else { Some((n(expected_offset), n(expected_length))) };
            assert_eq!(reveal_columns_banded(n(total), n(offset), n(length), n(fixed), n(target)), expected, "{id}");
        }
    }

    #[test]
    fn moves_the_two_axes_only_when_the_target_is_outside_the_viewport() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("table-reveal.json")).unwrap();
        for case in fixture["columns"].as_array().unwrap() {
            let get = |key| case[key].as_u64().unwrap() as u32;
            let expected = case["expected"].as_array().map(|pair| (pair[0].as_u64().unwrap() as u32, pair[1].as_u64().unwrap() as u32));
            assert_eq!(reveal_columns(get("total"), get("offset"), get("length"), get("target")), expected);
        }
        for case in fixture["rows"].as_array().unwrap() {
            let get = |key| case[key].as_f64().unwrap() as f32;
            let span = |key| {
                let pair = case[key].as_array().unwrap();
                [pair[0].as_f64().unwrap() as f32, pair[1].as_f64().unwrap() as f32]
            };
            assert_eq!(reveal_offset(get("offset"), get("maximum"), span("viewport"), span("item")), get("expected"));
        }
    }
}
