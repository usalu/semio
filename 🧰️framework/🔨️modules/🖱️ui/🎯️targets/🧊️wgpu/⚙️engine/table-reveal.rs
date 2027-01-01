//! 📍 Passive selection follows the presented table without changing focus or emitting a pick.

use super::*;
use semio_ui_wgpu_layout::layout::tree_window_row_extent_px;
use semio_ui_wgpu_mounted_layout::document_table;
use ui_contract::{TableBandAxis, TableCellPick, TABLE_COLUMN_WIDTH_PX};

#[path = "table-viewport.rs"]
mod viewport;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableCellReveal {
    pub scrolled: bool,
    pub columns: Option<(u32, u32)>,
}

fn table_node(tree: &UiTree, domain: &str, key: &str) -> Option<NodeId> {
    let document = tree.document()?;
    let mut pending = vec![tree.root?];
    for _ in 0..4 * ui_contract::UI_DOCUMENT_NODES {
        let id = pending.pop()?;
        if let Some(table) = document_table(tree, id) {
            if table.interaction_domain.as_ref().is_some_and(|name| name.as_str() == domain)
                && document.record(tree.document_id(id)?)?.key.as_str() == key {
                return Some(id);
            }
            continue;
        }
        pending.extend(tree.children(id));
    }
    None
}

impl Ui {
    /// 📊 Keeps a selection inside its own window, table and interaction domain.
    pub fn reveal_table_cell(&mut self, domain: &str, target: TableCellPick<'_>) -> Option<TableCellReveal> {
        let window = self.windows.get_mut(target.window).filter(|window| window.closing.is_none())?;
        let reversed = window.router.flow().block == ui_contract::FlowBlock::Up;
        let rtl = window.router.flow_inline().is_rtl();
        let tree = if window.presented_ready { &mut window.presented_tree } else { &mut window.tree };
        let id = table_node(tree, domain, target.table)?;
        let node = tree.node(id)?;
        let UiNode::Tree(owner) = &node.spec.0 else { return None };
        let props = document_table(tree, id)?;
        let frame = tree.absolute_rect(id)?;
        let section = owner.sections.first()?;
        let metrics = TreeRowMetrics::from_theme(&self.theme).with_presentation(owner.presentation);
        let (rows, pitch) = section.window.as_ref().map_or((section.items.len() as u32, metrics.row_height), |w| (w.total, tree_window_row_extent_px(w.row_extent)));
        let (x, y) = node.content_scroll_offset();
        let (horizontal, vertical) = node.content_scroll_axes();
        let pinned_rows = tree.pinned_table_row_count(id) as u32;
        let fixed = props.frozen_columns.unwrap_or(0);
        let local = props.columns.len() as u32;
        let (offset, total) = props.column_window.as_ref().map_or((fixed, local), |w| (w.offset, w.total));
        let axis = TableBandAxis::new(fixed, offset, props.columns.len(), total)?;
        if target.column >= total || frame.w <= 0. || !frame.w.is_finite() { return None; }
        let gutter = if props.row_headers.unwrap_or(false) { ui_contract::TABLE_ROW_HEADER_WIDTH_PX } else { 0.0 };
        let width = (frame.w - gutter).max(0.0);
        let pinned = ui_contract::table_pinned_columns(frame.w, gutter, fixed);
        let scrolling_width = width - pinned as f32 * TABLE_COLUMN_WIDTH_PX;
        let scrolling_columns = ((scrolling_width / TABLE_COLUMN_WIDTH_PX).ceil() as u32).max(1);
        let visible = fixed.saturating_add(scrolling_columns);
        let columns = props.column_window.as_ref().and_then(|_| viewport::column_slice(target.column, total, fixed, visible, offset, local - fixed));
        let top = viewport::reveal(target.row, rows, pitch, frame.h - metrics.header_height, pinned_rows, if reversed { -y } else { y })?;
        let max_x = (local as f32 * TABLE_COLUMN_WIDTH_PX - width).max(0.);
        let left = match axis.logical_to_materialized(target.column) {
            Some(column) => viewport::reveal(column, local, TABLE_COLUMN_WIDTH_PX, width, pinned, if rtl { max_x - x } else { x })?,
            None if columns.is_some() => 0.,
            None => return None,
        };
        let next = (
            if !horizontal { x } else if rtl { max_x - left } else { left },
            if !vertical { y } else if reversed { -top } else { top },
        );
        let scrolled = next != (x, y);
        if scrolled {
            tree.node_mut(id)?.state.scroll_offset = next;
            tree.mark_dirty(id, NodeFlags::DIRTY_PAINT);
            if window.presented_ready {
                window.advance_presented_interaction();
                mark_window_paint_dirty(window);
            }
        }
        Some(TableCellReveal { scrolled, columns })
    }
}
