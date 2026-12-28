//! 🖱️ A table press belongs to one pointer and one presented document revision.

use super::*;
use super::table_pointer::{column_at, pick_rectangle};
use semio_ui_wgpu_mounted_layout::{document_table, document_table_row};
use ui_contract::{TableBandAxis, TABLE_COLUMN_WIDTH_PX};

#[derive(Clone, Copy, Debug)]
pub(super) struct TablePointerDrag {
    pub pointer: u64,
    pub origin: NodeId,
    pub table: NodeId,
    pub generation: u64,
    pub revision: u64,
    pub anchor: (u32, u32),
    pub last: (u32, u32),
    pub moved: bool,
}

pub(super) struct TablePick {
    pub table: NodeId,
    pub generation: u64,
    pub revision: u64,
    pub coordinate: (u32, u32),
    pub command: UiCommand,
}

impl EventRouter {
    pub(super) fn table_pointer_drag_valid(&self, tree: &UiTree, drag: TablePointerDrag) -> bool {
        tree.document().is_some_and(|doc| doc.generation() == drag.generation && doc.revision().0 == drag.revision)
            && tree.node(drag.origin).is_some()
            && document_table(tree, drag.table).is_some()
            && self.focus.table_anchor.get(&drag.table) == Some(&drag.anchor)
    }

    pub(super) fn pointer_table_pick(&mut self, tree: &UiTree, hit: NodeId, x: f32, y: f32, modifiers: EventModifiers, owner: Option<NodeId>, previous: Option<(u32, u32)>) -> Option<TablePick> {
        let doc = tree.document()?;
        let row = if document_table_row(tree, hit).is_some() { hit } else {
            let node = tree.node(hit)?;
            if !matches!(&node.spec.0, UiNode::Text(_) | UiNode::Input(_)) { return None; }
            node.parent?
        };
        let row_props = document_table_row(tree, row)?;
        let table = tree.node(row)?.parent?;
        if owner.is_some_and(|id| id != table) { return None; }
        let props = document_table(tree, table)?;
        props.interaction_domain.as_ref()?;
        let granularity = props.granularity.as_ref()?.as_str();
        let bounds = tree.absolute_rect(table)?;
        let line = tree.absolute_rect(row)?;
        if !(bounds.y..bounds.y + bounds.h).contains(&y) || !(line.y..line.y + line.h).contains(&y) { return None; }
        let rows: Vec<_> = tree.children(table).filter(|id| document_table_row(tree, *id).is_some()).collect();
        let r = rows.iter().position(|id| *id == row)?;
        let fixed_rows = props.frozen_rows.unwrap_or(0);
        let fixed_columns = props.frozen_columns.unwrap_or(0);
        let (top, height) = props.window.as_ref().map_or((fixed_rows, rows.len() as u32), |w| (w.offset, w.total));
        let (left, width) = props.column_window.as_ref().map_or((fixed_columns, props.columns.len() as u32), |w| (w.offset, w.total));
        let row_axis = TableBandAxis::new(fixed_rows, top, rows.len(), height)?;
        let column_axis = TableBandAxis::new(fixed_columns, left, props.columns.len(), width)?;
        let rtl = self.flow_inline().is_rtl();
        let scroll = if rtl { line.x + line.w - bounds.x - bounds.w } else { bounds.x - line.x };
        let c = column_at(x - bounds.x, bounds.w, scroll.max(0.), fixed_columns, TABLE_COLUMN_WIDTH_PX, rtl)?;
        let coordinate = (row_axis.materialized_to_logical(r as u32)?, column_axis.materialized_to_logical(c)?);
        if Some(coordinate) == previous { return None; }
        let scope = row_props.cell_ids.get(c as usize)?.as_str();
        if scope.is_empty() { return None; }
        let merge = semio_ui_wgpu_layout::table::table_merge_for_modifiers(modifiers.shift, modifiers.ctrl || modifiers.meta, modifiers.alt);
        let anchor = self.focus.table_anchor.get(&table).copied().filter(|_| merge == "range");
        let ids = if let Some(start) = anchor {
            let mut cells = Vec::new();
            for (i, id) in rows.iter().enumerate() {
                let logical = row_axis.materialized_to_logical(i as u32)?;
                if !(start.0.min(coordinate.0)..=start.0.max(coordinate.0)).contains(&logical) { continue; }
                for (j, value) in document_table_row(tree, *id)?.cell_ids.iter().enumerate() {
                    cells.push(((logical, column_axis.materialized_to_logical(j as u32)?), value.as_str()));
                }
            }
            pick_rectangle(start, coordinate, cells)
        } else { vec![scope] };
        let targets: Vec<_> = ids.into_iter().map(|id| (id.to_owned(), granularity.to_owned())).collect();
        let command = self.interaction_pick_command(tree, table, if merge == "range" { "replace" } else { merge }, &targets)?;
        if anchor.is_none() { self.focus.table_anchor.insert(table, coordinate); }
        Some(TablePick { table, generation: doc.generation(), revision: doc.revision().0, coordinate, command })
    }
}
