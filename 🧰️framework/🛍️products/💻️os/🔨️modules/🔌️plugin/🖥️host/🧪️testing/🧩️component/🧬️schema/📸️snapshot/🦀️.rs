//! 🧫️ Neutral document snapshot carried by the real host component fixture.
use semio_os_kernel::{os_store as store,os_pack as pack,os_dsl as dsl};
use semio_framework_value_derive::{ToValue,FromValue};
#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[value(deny_unknown_fields)]
#[dsl(id="fixture.neutral-host-fixture.counter",layout="lines")]
pub struct Snapshot {pub count:i32}
#[path="🪶️sqlite/🦀️.rs"]
mod sqlite;
impl semio_framework_schema_composition::ArtifactCompositionFields for Snapshot {
    fn visit_child_refs<'a,V:semio_framework_schema_composition::ChildRefVisitor<'a>>(&'a self,_visitor:&mut V)->Result<(),V::Error>{Ok(())}
}
impl pack::snapshot::ArtifactDsl for Snapshot {
    const EXTENSION:&'static str="neutral-host-fixture";
    fn parse_dsl(text:&str)->Result<Self,store::TextError>{if text.trim().is_empty(){return Ok(Self::default());}semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error|store::TextError::from_value_error(error, store::TextSpan::at(1,1)))}
    fn print_dsl(&self)->String{semio_framework_pack_json::to_json_string(&semio_framework_value::ToValue::to_value(self))}
}
impl pack::snapshot::ArtifactPack for Snapshot {
    
    fn encode_pack_with(&self,options:&store::PackEncodeOptions)->Result<Vec<u8>,store::PackError>{semio_os_kernel::pack_rt::encode_document(&Self::__dsl_spec(),&self.__dsl_to_record(),options)}
    fn decode_pack_with(bytes:&[u8],options:&store::PackDecodeOptions)->Result<Self,store::PackError>{let(record,_)=semio_os_kernel::pack_rt::decode_document(bytes,&Self::__dsl_spec(),options)?;Self::__dsl_from_record(&record).map_err(store::serialization::text_error_to_pack_error)}
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> { Self::decode_pack_from_source_owned(source, options) }
    fn record_spec()->Option<semio_framework_dsl_record::RecordSpec>{Some(Self::__dsl_spec())}
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Snapshot {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}

fn sqlite_snapshot_codec()->Option<store::serialization::ArtifactSqliteSnapshotCodec>{Some(<Self as store::ArtifactSqliteSnapshotOperations>::sqlite_codec())}
}
