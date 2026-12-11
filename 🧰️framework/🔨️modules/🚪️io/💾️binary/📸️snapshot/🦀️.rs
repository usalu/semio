//! 📸️ Product-neutral snapshot representation contracts.
use semio_framework_value::{DslValue,ToValue,FromValue};
use semio_framework_pack_error::PackError;
use crate::record::{EncodeOptions as PackEncodeOptions,DecodeOptions as PackDecodeOptions};
use semio_framework_dsl_record::RecordSpecProducer;
pub use semio_framework_dsl_record::BorrowedRecordSpecProducer;
/// 🧬️ Native snapshot metadata is derived from the authored Pack schema.
pub trait ArtifactPackMetadata:Sized{
    const EXTENSION:&'static str;
    fn native_pack_schema_hash()->Option<[u8;32]>;
}
impl<T:ArtifactPack+super::ArtifactDsl> ArtifactPackMetadata for T{
    const EXTENSION:&'static str=<T as super::ArtifactDsl>::EXTENSION;
    fn native_pack_schema_hash() -> Option<[u8; 32]> {
        T::record_spec().map(|spec| crate::record::schema_hash(&spec))
            .or_else(|| T::authored_pack_protocol().map(semio_framework_hash::Sha256::digest))
    }
}

/// 📦️ A snapshot binary representation over first-party options, errors and authored record metadata.
pub trait ArtifactPack: Sized {
    fn encode_pack_with(&self, options: &PackEncodeOptions) -> Result<Vec<u8>, PackError>;
    fn decode_pack_with(bytes: &[u8], options: &PackDecodeOptions) -> Result<Self, PackError>;

    /// 📖 Decodes a reference Pack on a borrowed byte source. Native codecs can read its pages directly.
    fn decode_pack_from_source(source: &dyn semio_framework_value::ByteReadSource, options: &PackDecodeOptions) -> Result<Self, PackError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        let extent = source.byte_len();
        if extent as u64 > options.limits.max_file_len {
            return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "Pack byte source exceeds its decode limit").into());
        }
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(extent).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "reference Pack input allocation refused"))?;
        bytes.resize(extent, 0);
        if source.read_bytes(0, &mut bytes) != extent {
            return Err(ValueError::invariant("reference Pack byte source changed during decode").into());
        }
        Self::decode_pack_with(&bytes, options)
    }

    /// 🎒️ `encode_pack_with` at default options — infallible in practice (mirrors
    /// `ArtifactDsl::print_dsl`'s infallible signature); panics only on a `PackLimits` overflow.
    fn encode_pack(&self) -> Vec<u8> {
        self.encode_pack_with(&PackEncodeOptions::default()).expect("default-options pack encode is infallible")
    }

    /// 📕️ `decode_pack_with` at default (Standard) verification.
    fn decode_pack(bytes: &[u8]) -> Result<Self, PackError> {
        Self::decode_pack_with(bytes, &PackDecodeOptions::default())
    }

    /// 📜 The existing binary protocol that defines a handwritten Pack representation.
    fn authored_pack_protocol() -> Option<&'static [u8]> {
        None
    }

    /// 🧬️ The authored structural field specification, when present.
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        None
    }

    /// 🏭️ Exposes only an authentically authored native metadata constructor.
    fn record_spec_producer() -> Option<RecordSpecProducer> { None }

}


impl ArtifactPack for semio_framework_value::DslValue {
 fn encode_pack_with(&self,options:&PackEncodeOptions)->Result<Vec<u8>,PackError>{
  let spec=semio_framework_dsl_record::RecordSpec::new(None,semio_framework_dsl_record::RecordLayout::Lines,vec![semio_framework_dsl_record::FieldSpec::new(1,"value",semio_framework_dsl_record::Shape::Value)]);
  let mut fields=semio_framework_dsl_record::RecordFields::default();fields.insert(1,semio_framework_dsl_record::FieldValue::Value(self.clone()));
  crate::record::encode_document(&spec,&semio_framework_dsl_record::RecordValue{fields},options).map_err(PackError::from)
 }
 fn decode_pack_with(bytes:&[u8],options:&PackDecodeOptions)->Result<Self,PackError>{
  let spec=semio_framework_dsl_record::RecordSpec::new(None,semio_framework_dsl_record::RecordLayout::Lines,vec![semio_framework_dsl_record::FieldSpec::new(1,"value",semio_framework_dsl_record::Shape::Value)]);
  let(record,_)=crate::record::decode_document(bytes,&spec,options).map_err(PackError::from)?;
  Ok(match record.get(1){Some(semio_framework_dsl_record::FieldValue::Value(value))=>value.clone(),_=>Self::Null})
 }
}

impl ArtifactPack for semio_framework_replication_interaction::InteractionState {
    fn encode_pack_with(&self, options: &PackEncodeOptions) -> Result<Vec<u8>, PackError> {
        let value = <Self as ToValue>::to_value(self);
        <DslValue as ArtifactPack>::encode_pack_with(&value, options)
    }
    fn decode_pack_with(bytes: &[u8], options: &PackDecodeOptions) -> Result<Self, PackError> {
        let value = <DslValue as ArtifactPack>::decode_pack_with(bytes, options)?;
        <Self as FromValue>::from_value(value).map_err(PackError::from)
    }
}
