//! 📥 Paid field receivers for WAV's tagged inline Pack records.
use super::{WavChunkRef, WavData};
use crate::store;
use semio_framework_dsl_record::{DslOwnedReceivingField, DslReceivingField, FieldValue, receiving::{NativeSnapshotDecodeOwner, ReceivingOutcome, receive_decoded, owned::{self, MappedReceiving, OwnedReceivingMap, OwnedTake}}};
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand, ValueError};

#[derive(Clone, Copy, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned)]
enum DataKind { Pcm16, Pcm8, Float32, Raw }
#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned)]
pub struct DataFrame { kind: DataKind, pcm16: Option<Vec<i16>>, pcm8: Option<Vec<u8>>, float32: Option<Vec<f32>>, raw: Option<Vec<u8>> }
pub struct DataMap;
impl OwnedReceivingMap<DataFrame> for DataMap {
    type Output = WavData;
    fn map_demand(frame: &DataFrame) -> Result<RetirementDemand, ValueError> {
        let present = [frame.pcm16.is_some(), frame.pcm8.is_some(), frame.float32.is_some(), frame.raw.is_some()];
        let selected = match frame.kind { DataKind::Pcm16 => 0, DataKind::Pcm8 => 1, DataKind::Float32 => 2, DataKind::Raw => 3 };
        if present.iter().enumerate().any(|(index, value)| *value != (index == selected)) { return Err(owned::invalid()); }
        Ok(owned::payload::<WavData>())
    }
    fn map_into(input: &mut Option<DataFrame>, output: &mut Option<WavData>, effect: &mut RetainedAllocationEffect<'_>) -> OwnedTake {
        let result = (|| {
            if output.is_some() { return Err(owned::invariant()); }
            let demand = Self::map_demand(input.as_ref().ok_or_else(owned::invariant)?)?;
            if !owned::admits(effect, demand) { return Ok(Default::default()); }
            owned::perform(effect)?;
            let frame = input.take().ok_or_else(owned::invariant)?;
            *output = Some(match frame.kind {
                DataKind::Pcm16 => WavData::Pcm16(frame.pcm16.ok_or_else(owned::invariant)?),
                DataKind::Pcm8 => WavData::Pcm8(frame.pcm8.ok_or_else(owned::invariant)?),
                DataKind::Float32 => WavData::Float32(frame.float32.ok_or_else(owned::invariant)?),
                DataKind::Raw => WavData::Raw(frame.raw.ok_or_else(owned::invariant)?),
            });
            Ok(owned::receipt(demand))
        })();
        owned::done(effect, result)
    }
}
impl DslOwnedReceivingField for WavData {
    type Cursor = MappedReceiving<DataFrame, DataMap>;
    fn receiving_cursor() -> Self::Cursor { MappedReceiving::new() }
}
impl DslReceivingField for WavData {
    fn receive_value(value: &FieldValue, output: &mut Option<Self>, owner: &mut NativeSnapshotDecodeOwner<'_, '_>) -> ReceivingOutcome {
        receive_decoded(value, output, owner)
    }
}
#[derive(Clone, Copy, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned)]
enum ChunkKind { Format, Samples, Other }
#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned)]
pub struct ChunkFrame { kind: ChunkKind, index: Option<u64> }
pub struct ChunkMap;
impl OwnedReceivingMap<ChunkFrame> for ChunkMap {
    type Output = WavChunkRef;
    fn map_demand(frame: &ChunkFrame) -> Result<RetirementDemand, ValueError> {
        if frame.index.is_some() != matches!(frame.kind, ChunkKind::Other) { return Err(owned::invalid()); }
        Ok(owned::payload::<WavChunkRef>())
    }
    fn map_into(input: &mut Option<ChunkFrame>, output: &mut Option<WavChunkRef>, effect: &mut RetainedAllocationEffect<'_>) -> OwnedTake {
        let result = (|| {
            if output.is_some() { return Err(owned::invariant()); }
            let demand = Self::map_demand(input.as_ref().ok_or_else(owned::invariant)?)?;
            if !owned::admits(effect, demand) { return Ok(Default::default()); }
            owned::perform(effect)?;
            let frame = input.take().ok_or_else(owned::invariant)?;
            *output = Some(match frame.kind {
                ChunkKind::Format => WavChunkRef::Format,
                ChunkKind::Samples => WavChunkRef::Samples,
                ChunkKind::Other => WavChunkRef::Other(frame.index.ok_or_else(owned::invariant)?),
            });
            Ok(owned::receipt(demand))
        })();
        owned::done(effect, result)
    }
}
impl DslOwnedReceivingField for WavChunkRef {
    type Cursor = MappedReceiving<ChunkFrame, ChunkMap>;
    fn receiving_cursor() -> Self::Cursor { MappedReceiving::new() }
}
impl DslReceivingField for WavChunkRef {
    fn receive_value(value: &FieldValue, output: &mut Option<Self>, owner: &mut NativeSnapshotDecodeOwner<'_, '_>) -> ReceivingOutcome {
        receive_decoded(value, output, owner)
    }
}
impl store::os_store::codec_registry::native_snapshot::OriginalArtifactPackReceiving for super::WavSnapshot {
    type Receiving = store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving<Self>;
    fn original_pack_birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<Self::Receiving>(), depth: 1, ..Default::default() }
    }
    fn admit_original_pack(source: &[u8], limits: pack::PackLimits, native: &semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant) -> Result<Option<(Self::Receiving, semio_framework_value::RetainedCloneProgress)>, ValueError> {
        Self::Receiving::admit(source, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), limits, native, grant)
    }
}

#[cfg(test)]
#[path = "receiving-tests.rs"]
mod tests;
