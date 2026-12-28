//! 🎮️ Batches bounded codec steps under one retained browser turn.

use semio_framework_value::RetainedCloneGrant;
use semio_s_plugin_block_exchange::IMPORT_FILE_BYTES;
use semio_s_plugin_block_exchange::file_base64::{Base64Control, Base64ControlError, Base64DecodeCursor, Base64DecodeState, Base64DecodeReceipt};

pub(super) fn advance(
    cursor: &mut Base64DecodeCursor<'static>, fuel: usize, grant: RetainedCloneGrant, should_yield: &dyn Fn() -> bool, cancelled: &dyn Fn() -> bool,
) -> (Result<Base64DecodeState, Base64ControlError>, Base64DecodeReceipt) {
    let mut total = Base64DecodeReceipt::default();
    let mut can_continue = |_| !cancelled();
    let mut control = Base64Control { maximum_output_bytes: IMPORT_FILE_BYTES, progress: &mut can_continue };
    while total.work_units < fuel && !should_yield() && !cancelled() {
        let copy = grant.maximum_copy_bytes - total.copied_bytes;
        let capacity = grant.maximum_capacity_bytes - total.allocated_capacity_bytes;
        let mut work = fuel - total.work_units;
        if cursor.next_copy_byte_demand(work) > copy { work = work.min(copy / 3 * 4); }
        let demand = cursor.next_work_demand(work);
        if cursor.next_capacity_byte_demand() > capacity || (demand == 0 && cursor.refusal().is_none()) { break; }
        let result = cursor.step(demand, &mut control);
        let step = cursor.last_turn_receipt();
        total.work_units += step.work_units;
        total.read_bytes += step.read_bytes;
        total.copied_bytes += step.copied_bytes;
        total.allocated_capacity_bytes += step.allocated_capacity_bytes;
        if !matches!(result, Ok(Base64DecodeState::Pending)) || step.work_units == 0 ||
            total.allocated_capacity_bytes > grant.maximum_capacity_bytes { return (result, total); }
    }
    (Ok(Base64DecodeState::Pending), total)
}
