//! 🔌️ Native Wires Pack preserves explicit intrinsic nodes and the independent child handle.
pub const COMPONENT_PROTOCOL_SEMIO:&str=include_str!("📡️.protocol.semio");
pub const COMPONENT_PROTOCOL_PATH:&str=concat!(module_path!(),"::📡️.protocol.semio");
use crate::WiresSnapshot;
pub(crate)fn print_pack_record_text(snapshot:&WiresSnapshot)->String{semio_framework_dsl_record::print(&pack::record(snapshot),&pack::record_spec(),semio_framework_dsl_record::JoinMode::Document)}
pub(crate)fn parse_pack_record_text(body:&str)->Result<WiresSnapshot,semio_framework_diagnostic::TextError>{let record=semio_framework_dsl_record::parse(body,&pack::record_spec(),&semio_framework_dsl_record::ParseOptions{limits:semio_framework_diagnostic::Limits::default(),mode:semio_framework_dsl_record::SourceMode::Document})?;pack::reconstruct_record(&record)}
impl semio_os_kernel::os_store::ArtifactPack for WiresSnapshot{
 fn encode_pack_with(&self,options:&store::PackEncodeOptions)->Result<Vec<u8>,store::PackError>{let inner=store::pack_rt::encode_document(&pack::record_spec(),&pack::record(self),options)?;let envelope=store::semio_format::SemioEnvelope::from_envelope_id(<Self as semio_os_kernel::os_store::ArtifactDsl>::envelope_id(),store::semio_format::Component::Pack,1).map_err(|error| store::PackError::from(error.into_value_error()))?;Ok(store::semio_format::wrap_binary(&envelope,&inner))}
 fn decode_pack_with(bytes:&[u8],options:&store::PackDecodeOptions)->Result<Self,store::PackError>{let(envelope,inner)=store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;if !envelope.matches_identity(<Self as semio_os_kernel::os_store::ArtifactDsl>::envelope_id(),store::semio_format::Component::Pack,1){return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "Wires Pack envelope differs")))}let(record,_)=store::pack_rt::decode_document(&inner,&pack::record_spec(),options)?;pack::reconstruct_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)}
 fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> { Self::decode_pack_from_source_owned(source, options) }
 fn record_spec()->Option<semio_framework_dsl_record::RecordSpec>{Some(pack::record_spec())}
 
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for WiresSnapshot {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}

fn sqlite_snapshot_codec()->Option<store::os_store::serialization::ArtifactSqliteSnapshotCodec>{Some(<Self as store::os_store::ArtifactSqliteSnapshotOperations>::sqlite_codec())}
}





#[path="📦️pack/🦀️.rs"]
pub mod pack;

/// 🫴️ Declares this owner’s actual controlled native record factories.
impl semio_os_kernel::os_store::ArtifactNativeSnapshot for WiresSnapshot {
 fn decode_native_snapshot(payload:semio_os_kernel::os_store::NativeSnapshotInput<'_>,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<Self,semio_framework_value::ValueError>{store::decode_native_snapshot_record(payload,<Self as semio_os_kernel::os_store::ArtifactDsl>::envelope_id(),pack::record_spec_producer(),|record,native|{let maximum=native.maximum_bytes();pack::reconstruct_record_controlled(record,native,maximum,maximum)},control)}
 fn encode_native_snapshot(&self,encoding:semio_os_kernel::os_store::NativeSnapshotEncoding,control:&mut semio_framework_value::NativeEncodeControl<'_>)->Result<store::io_schema::IoPayload,semio_framework_value::ValueError>{store::encode_native_snapshot_record(encoding,<Self as semio_os_kernel::os_store::ArtifactDsl>::envelope_id(),pack::record_spec_producer(),|native|{let maximum=native.maximum_bytes();pack::record_controlled_semantic(self,native,maximum,maximum)},control)}
}

//#region 🧩️ArtifactItems2
pub mod artifact_items_2 {
//#region 🔖️ContentChild
/// 🕸️ Owned CHILD handle type for the composed `s.stdio.semio@v1/graph` board.
pub type WiresContentChild = store::os_store::artifact_child::ArtifactChild<SemioGraphSnapshot>;
pub use semio_s_artifact_stdio_semio_graph::schema::snapshot::{GraphEdgeId, GraphNodeId, SemioGraphEdge, SemioGraphNode, SemioGraphSnapshot, STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA};
//#endregion 🔖️ContentChild
}
//#endregion 🧩️ArtifactItems2
