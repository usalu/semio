//! 🧹️ A drag that starts on a toggle row action sweeps the same action of the rows it passes and dispatches the verb once
//! on release, with the targets' arguments joined (`ui_contract::merge_swept_args`). See [`super`].

use super::*;

/// 🧹️ One running sweep: the pressed row's action, where it was pressed and the rows swept so far.
#[derive(Clone, Debug)]
pub(super) struct RowActionSweep {
    row: NodeId,
    index: usize,
    origin: (f32, f32),
    swept: Vec<(NodeId, usize)>,
}

impl RowActionSweep {
    /// 🪡️ The same sweep on the rows of a rebuilt tree; `None` once the pressed row is gone.
    pub(super) fn remapped(&self, mut remap: impl FnMut(NodeId) -> Option<NodeId>) -> Option<Self> {
        let row = remap(self.row)?;
        Some(Self { row, index: self.index, origin: self.origin, swept: self.swept.iter().filter_map(|(row, index)| Some((remap(*row)?, *index))).collect() })
    }
}

fn row_action<'a>(tree: &'a UiTree, row: NodeId, index: usize) -> Option<&'a ui_contract::RowAction> {
    match &tree.document()?.record(tree.document_id(row)?)?.component {
        ui_contract::Component::TreeItem(item) => item.row_actions.get(index),
        ui_contract::Component::TableRow(item) => item.row_actions.get(index),
        _ => None,
    }
}

fn mark_swept(tree: &mut UiTree, row: NodeId, swept: bool) {
    if let Some(node) = tree.node_mut(row) {
        node.flags.set(NodeFlags::ACTIVE, swept);
    }
    tree.mark_dirty(row, NodeFlags::DIRTY_PAINT);
}

impl EventRouter {
    /// 👇️ Starts a sweep when the press lands on an enabled toggle action.
    pub(super) fn begin_row_action_sweep(&mut self, tree: &UiTree, row: NodeId, x: f32, y: f32) {
        self.row_action_sweep = self
            .pointer_row_action(tree, row, x, y)
            .filter(|index| row_action(tree, row, *index).is_some_and(|action| action.pressed.is_some() && !action.disabled))
            .map(|index| RowActionSweep { row, index, origin: (x, y), swept: vec![(row, index)] });
    }

    /// 👉️ Sweeps every row between the press and `y` at the pressed icon's column, so going back shrinks the sweep.
    pub(super) fn extend_row_action_sweep(&mut self, tree: &mut UiTree, root: NodeId, y: f32) {
        let Some(mut sweep) = self.row_action_sweep.take() else { return };
        let Some(verb) = row_action(tree, sweep.row, sweep.index).map(|action| action.verb.clone()) else { return };
        let (x, from) = sweep.origin;
        let step = (self.tree_drag_metrics.row_height / 2.0).max(1.0);
        let samples = ((y - from).abs() / step).ceil() as usize;
        let mut swept = vec![(sweep.row, sweep.index)];
        for sample in 1..=samples {
            let at = from + (y - from) * sample as f32 / samples as f32;
            let Some(row) = self.hit_test(tree, root, x, at) else { continue };
            let Some(index) = self.pointer_row_action(tree, row, x, at) else { continue };
            if row_action(tree, row, index).is_some_and(|action| action.verb == verb && !action.disabled) && !swept.iter().any(|(known, _)| *known == row) {
                swept.push((row, index));
            }
        }
        for (row, _) in &sweep.swept {
            mark_swept(tree, *row, false);
        }
        if swept.len() > 1 {
            for (row, _) in &swept {
                mark_swept(tree, *row, true);
            }
        }
        sweep.swept = swept;
        self.row_action_sweep = Some(sweep);
    }

    /// ☝️ Ends the sweep. `true` when it covered more than the pressed row, so the release is not also a click.
    pub(super) fn finish_row_action_sweep(&mut self, tree: &mut UiTree, commands: &mut Vec<UiCommand>) -> bool {
        let Some(sweep) = self.row_action_sweep.take() else { return false };
        if sweep.swept.len() < 2 {
            return false;
        }
        for (row, _) in &sweep.swept {
            mark_swept(tree, *row, false);
        }
        let args = sweep.swept.iter().map(|(row, index)| tree.authored_tree_item(*row)?.actions.as_deref()?.get(*index)?.action.args.clone()).collect::<Option<Vec<_>>>();
        if let (Some(merged), Some(UiCommand::App { window_id, mut intent })) = (args.and_then(|args| ui_contract::merge_swept_args(&args)), self.row_action_command(tree, sweep.row, sweep.index)) {
            intent.args = Some(merged);
            commands.push(UiCommand::App { window_id, intent });
        }
        true
    }

    /// 🧹️ Drops a running sweep without dispatching.
    pub(super) fn cancel_row_action_sweep(&mut self, tree: &mut UiTree) -> bool {
        let Some(sweep) = self.row_action_sweep.take() else { return false };
        for (row, _) in &sweep.swept {
            mark_swept(tree, *row, false);
        }
        sweep.swept.len() > 1
    }
}
