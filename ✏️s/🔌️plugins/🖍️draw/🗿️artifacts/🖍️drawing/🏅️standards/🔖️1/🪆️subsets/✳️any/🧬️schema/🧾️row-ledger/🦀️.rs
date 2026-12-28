//! 🧾️ What the layer rows of every drawing held in this process weigh, each shared row once.
use crate::{DrawingLayerNode, Shared, SharedList};
use semio_framework_value_shared::Ledger;
use std::sync::Mutex;

/// 🕰️ Row bytes above which history gives up its oldest retained snapshots.
pub const HISTORY_ROW_BYTES: usize = 256 * 1024 * 1024;
/// ⏭️ Entries one settle call looks at, so that accounting never takes a whole turn.
const SETTLE: usize = 4096;

static ROWS: Mutex<Ledger<DrawingLayerNode>> = Mutex::new(Ledger::new());

fn weight(layer: &DrawingLayerNode) -> usize {
    let base = crate::layer_base(layer);
    let own = std::mem::size_of::<DrawingLayerNode>() + base.id.allocated_bytes() + base.name.allocated_bytes() + base.blend_mode.allocated_bytes();
    own + match layer {
        DrawingLayerNode::Path(path) => path.segments.allocated_bytes(),
        DrawingLayerNode::Group(group) => group.children.len() * std::mem::size_of::<Shared<DrawingLayerNode>>(),
        _ => 0,
    }
}

/// 📥️ Enters the rows of `layers` not seen before; a known row and everything under it is skipped.
pub fn observe(layers: &SharedList<DrawingLayerNode>) {
    let Ok(mut ledger) = ROWS.lock() else { return };
    let mut waiting = vec![layers];
    while let Some(list) = waiting.pop() {
        for at in 0..list.len() {
            let Some(row) = list.row(at) else { continue };
            if ledger.enter(row, weight) {
                if let DrawingLayerNode::Group(group) = &**row {
                    waiting.push(&group.children);
                }
            }
        }
    }
}

/// 🚨️ Whether history holds more row bytes than it may, after letting go of some released entries.
pub fn over_history_budget() -> bool {
    let Ok(mut ledger) = ROWS.lock() else { return false };
    ledger.settle(SETTLE);
    ledger.bytes() > HISTORY_ROW_BYTES
}
