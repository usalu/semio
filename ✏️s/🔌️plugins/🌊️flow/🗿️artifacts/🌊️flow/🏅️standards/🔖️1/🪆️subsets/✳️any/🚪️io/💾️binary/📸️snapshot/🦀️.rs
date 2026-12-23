//! 📦️ Flow artifact — binary document surface + laws (constitutional: pack).

//#region 📡️SemioProtocol
/// 📡️ Normative handcrafted binary protocol for this facet (`dialect protocol`).
pub const COMPONENT_PROTOCOL_SEMIO: &str = include_str!("📡️.protocol.semio");
pub const COMPONENT_PROTOCOL_PATH: &str = concat!(module_path!(), "::📡️.protocol.semio");
//#endregion 📡️SemioProtocol

use crate::FlowSnapshot;
use store::PackError;

/// 📦️ Encodes a `FlowSnapshot` to its binary pack form.
pub fn encode(snapshot: &FlowSnapshot) -> Vec<u8> {
    pack::snapshot::ArtifactPack::encode_pack(snapshot)
}

/// 📖️ Decodes a `FlowSnapshot` from its binary pack form.
pub fn decode(bytes: &[u8]) -> Result<FlowSnapshot, PackError> {
    <FlowSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)
}

//#region 🧪️Tests

//#endregion 🧪️Tests

#[allow(unused_imports)]
mod snapshot_codec {
use super::*;
use crate::standards::v1::subsets::any::schema::snapshot::*;
use crate::{flow_content_child_handle_and_cache, flow_working_scene, FlowContentChild};
use framework_schema::ArtifactSchema;

/// 📦️ Typed physical Pack record for the same six literal strings.
impl pack::snapshot::ArtifactPack for FlowSnapshot{
 
 fn encode_pack_with(&self,options:&store::PackEncodeOptions)->Result<Vec<u8>,store::PackError>{
  let body=store::pack_rt::encode_document(&Self::__dsl_spec(),&self.__dsl_to_record(),options)?;
  let envelope=store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(),store::semio_format::Component::Pack,1).map_err(|e|store::PackError::from(e.into_value_error()))?;Ok(store::semio_format::wrap_binary(&envelope,&body))
 }
 fn decode_pack_with(bytes:&[u8],options:&store::PackDecodeOptions)->Result<Self,store::PackError>{
  let(envelope,body)=store::semio_format::unwrap_binary(bytes).map_err(|e|store::PackError::from(e.into_value_error()))?;
  if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(),store::semio_format::Component::Pack,1){return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "Flow pack identity differs")))}
  let(record,_)=store::pack_rt::decode_document(&body,&Self::__dsl_spec(),options)?;Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
 }
 fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S,options:&store::PackDecodeOptions)->Result<Self,store::PackError>{
  let(envelope,body)=store::semio_format::unwrap_binary_source(source).map_err(|e|store::PackError::from(e.into_value_error()))?;
  if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(),store::semio_format::Component::Pack,1){return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "Flow pack identity differs")))}
  let(record,_)=store::pack_rt::decode_document_from_source(&body,&Self::__dsl_spec(),options)?;Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
 }
 fn record_spec()->Option<semio_framework_dsl_record::RecordSpec>{Some(Self::__dsl_spec())}
}
impl pack::snapshot::ArtifactNativeSnapshot for FlowSnapshot {
    fn decode_native_snapshot(payload: pack::snapshot::NativeSnapshotInput<'_>, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Self, semio_framework_value::ValueError> {
        store::decode_native_snapshot_record(payload, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), Self::__dsl_spec_producer(), |record, native| Self::__dsl_from_record_controlled(record, native), control)
    }
    fn encode_native_snapshot(&self, encoding: pack::snapshot::NativeSnapshotEncoding, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<store::io_schema::IoPayload, semio_framework_value::ValueError> {
        store::encode_native_snapshot_record(encoding, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), Self::__dsl_spec_producer(), |native| self.__dsl_to_record_controlled(native), control)
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for FlowSnapshot {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}

fn sqlite_snapshot_codec()->Option<store::os_store::serialization::ArtifactSqliteSnapshotCodec>{Some(<Self as store::os_store::ArtifactSqliteSnapshotOperations>::sqlite_codec())}
}
}
#[cfg(test)] pub use snapshot_codec::*;