//! 📏 Fixed native range outcome encoding with no dynamic allocation.
use crate::ShardOutcome;

pub(crate) const NATIVE_RANGE_WIRE_BYTES: usize = 359;

fn u64_le(out: &mut [u8; NATIVE_RANGE_WIRE_BYTES], cursor: &mut usize, value: u64) {
    out[*cursor..*cursor + 8].copy_from_slice(&value.to_le_bytes());
    *cursor += 8;
}

/// 📦 Writes a canonical fixed range frame into caller-owned storage.
#[derive(Clone, Copy)]
pub(crate) struct RangeWireProjection {
    pub(crate) retained_policy: semio_framework_value::RetainedCloneGrant,
    pub(crate) work_fuel: u64,
    pub(crate) source_spent: semio_framework_value::RetainedCloneProgress,
    pub(crate) source_work: u64,
}

pub(crate) struct RangeWireFields<'a> {
    pub(crate) actor: u64,
    pub(crate) input: &'a crate::RetainedTurnInput,
    pub(crate) deadline_us: u64,
    pub(crate) sequence: u64,
    pub(crate) bytes: &'a [u8; crate::ORIGINAL_RANGE_SOURCE_BYTES],
}

#[allow(dead_code)]
pub(crate) fn encode_range_wire(packet: &ShardOutcome, out: &mut [u8; NATIVE_RANGE_WIRE_BYTES]) -> bool {
    encode_range_wire_projected(packet, out, None)
}

pub(crate) fn encode_range_wire_projected(packet: &ShardOutcome, out: &mut [u8; NATIVE_RANGE_WIRE_BYTES], projection: Option<RangeWireProjection>) -> bool {
    let ShardOutcome::OriginalRange { actor, input, retained_policy, work_fuel, deadline_us, receiving_sequence, source_spent, source_work_units_spent, bytes } = packet else { return false };
    let projection = projection.unwrap_or(RangeWireProjection { retained_policy: *retained_policy, work_fuel: *work_fuel, source_spent: *source_spent, source_work: *source_work_units_spent });
    encode_range_fields(RangeWireFields { actor: *actor, input, deadline_us: *deadline_us, sequence: *receiving_sequence, bytes }, out, projection);
    true
}

pub(crate) fn encode_range_fields(fields: RangeWireFields<'_>, out: &mut [u8; NATIVE_RANGE_WIRE_BYTES], projection: RangeWireProjection) {
    let RangeWireFields { actor, input, deadline_us, sequence, bytes } = fields;
    let retained_policy = projection.retained_policy;
    let work_fuel = projection.work_fuel;
    let source_spent = projection.source_spent;
    let source_work_units_spent = projection.source_work;
    out[0] = 9;
    let mut at = 1;
    for value in [actor, input.operation, input.generation, input.epoch, input.work.clock_binding, input.work.absolute_deadline_us, input.work.fuel, input.grant.maximum_items as u64, input.grant.maximum_copy_bytes as u64, input.grant.maximum_capacity_bytes as u64, input.grant.maximum_release_bytes as u64, input.grant.maximum_depth as u64, source_spent.copied_items as u64, source_spent.copied_bytes as u64, source_spent.retained_capacity_bytes as u64, source_spent.released_bytes as u64, source_work_units_spent] { u64_le(out, &mut at, value); }
    out[at] = 0;
    out[at + 1] = 0;
    at += 2;
    for value in [retained_policy.maximum_items as u64, retained_policy.maximum_copy_bytes as u64, retained_policy.maximum_capacity_bytes as u64, retained_policy.maximum_release_bytes as u64, retained_policy.maximum_depth as u64, work_fuel, deadline_us, sequence] { u64_le(out, &mut at, value); }
    out[at..].copy_from_slice(bytes);
}
