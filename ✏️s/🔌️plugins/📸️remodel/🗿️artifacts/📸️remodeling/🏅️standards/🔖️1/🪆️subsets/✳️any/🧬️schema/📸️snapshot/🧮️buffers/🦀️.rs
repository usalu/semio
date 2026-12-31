//! 🧮️ Buffers of the remodeling snapshot: the float sample buffer and the byte buffer with their DSL field bindings. See [`super`].

use super::asset_handles_and_durable_content::{remodeling_durable_chunk, RemodelingDurableArtifactStore};
use semio_framework_value_derive::{FromValue, ToValue};
use serde::{Deserialize, Serialize};

//#region 🔖️Buffers
/// ☁️ Literal samples or an explicit reference to snapshot-owned raw content.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[dsl(block)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Float32Buffer {
    #[dsl(key = "inline")]
    Inline { values: Vec<f32> },
    #[dsl(key = "content")]
    Content { content_id: String, chunk_count: u64 },
}

impl Default for Float32Buffer {
    fn default() -> Self { Self::Inline { values: Vec::new() } }
}

impl Float32Buffer {
    pub fn from_f32_slice(values: &[f32]) -> Self { Self::Inline { values: values.to_vec() } }
    pub fn to_f32_vec(&self) -> Vec<f32> { match self { Self::Inline { values } => values.clone(), Self::Content { .. } => Vec::new() } }
    pub fn content_reference(&self) -> Option<(&str, u64)> { match self { Self::Content { content_id, chunk_count } => Some((content_id, *chunk_count)), Self::Inline { .. } => None } }
    pub fn to_f32_vec_from(&self, store: &RemodelingDurableArtifactStore) -> Vec<f32> {
        let Some((content_id, chunk_count)) = self.content_reference() else { return self.to_f32_vec() };
        let Some(artifact) = store.get(content_id).filter(|artifact| artifact.kind == "sparse" && u64::try_from(artifact.chunks.len()).ok() == Some(chunk_count)) else { return Vec::new() };
        let mut values = Vec::new();
        for leaf in &artifact.chunks {
            let Some(bytes) = remodeling_durable_chunk(leaf) else { return Vec::new() };
            let (chunks, remainder) = bytes.as_chunks::<4>();
            if !remainder.is_empty() { return Vec::new(); }
            values.extend(chunks.iter().map(|chunk| f32::from_le_bytes(*chunk)));
        }
        values
    }
    pub fn is_empty(&self) -> bool { match self { Self::Inline { values } => values.is_empty(), Self::Content { chunk_count, .. } => *chunk_count == 0 } }
}

fn float32_buffer_variants() -> semio_framework_dsl_record::BorrowedShape {
    semio_framework_dsl_record::BorrowedShape::Statements(<Float32Buffer as semio_framework_dsl_record::BorrowedDslVariants>::VARIANTS)
}

impl semio_framework_dsl_record::BorrowedDslField for Float32Buffer {
    const SHAPE: semio_framework_dsl_record::BorrowedShape = semio_framework_dsl_record::BorrowedShape::Block(float32_buffer_variants);
}

impl semio_framework_dsl_record::DslField for Float32Buffer {
    fn shape() -> semio_framework_dsl_record::Shape { semio_framework_dsl_record::Shape::Block(Box::new(semio_framework_dsl_record::Shape::Statements(<Self as semio_framework_dsl_record::DslVariants>::variants()))) }
    fn shape_controlled<C: semio_framework_dsl_record::NativeSchemaControl>(control: &mut C) -> Result<semio_framework_dsl_record::Shape, semio_framework_value::ValueError> {
        let shape = semio_framework_dsl_record::Shape::Statements(<Self as semio_framework_dsl_record::DslVariants>::variants_controlled(control)?);
        Ok(semio_framework_dsl_record::Shape::Block(semio_framework_dsl_record::producer::boxed(shape, control)?))
    }
    fn to_value(&self) -> semio_framework_dsl_record::FieldValue { semio_framework_dsl_record::FieldValue::Block(Box::new(semio_framework_dsl_record::FieldValue::Statements(vec![<Self as semio_framework_dsl_record::DslVariants>::to_named_record(self)]))) }
    fn to_value_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<semio_framework_dsl_record::FieldValue, semio_framework_value::ValueError> {
        let mut statements = control.allocate_vec(1)?;
        control.charge(size_of::<semio_framework_dsl_record::FieldValue>())?;
        statements.push(<Self as semio_framework_dsl_record::DslVariants>::to_named_record_controlled(self, control)?);
        Ok(semio_framework_dsl_record::FieldValue::Block(Box::new(semio_framework_dsl_record::FieldValue::Statements(statements))))
    }
    fn from_value(value: &semio_framework_dsl_record::FieldValue) -> Result<Self, String> {
        let semio_framework_dsl_record::FieldValue::Block(value) = value else { return Err("expected a float-buffer block".into()) };
        let semio_framework_dsl_record::FieldValue::Statements(statements) = value.as_ref() else { return Err("expected a float-buffer variant".into()) };
        let [(keyword, record)] = statements.as_slice() else { return Err("expected one float-buffer variant".into()) };
        <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, record).map_err(|error| error.to_string())
    }
    fn from_value_controlled(value: &semio_framework_dsl_record::FieldValue, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Self, semio_framework_value::ValueError> {
        control.checkpoint()?;
        let semio_framework_dsl_record::FieldValue::Block(value) = value else { return Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "expected a float-buffer block")) };
        let semio_framework_dsl_record::FieldValue::Statements(statements) = value.as_ref() else { return Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "expected a float-buffer variant")) };
        let [(keyword, record)] = statements.as_slice() else { return Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "expected one float-buffer variant")) };
        <Self as semio_framework_dsl_record::DslVariants>::from_named_record_controlled(keyword, record, control)
    }
}

/// 🧱 Literal octets owned by a snapshot or a typed reconstruction operation: one base64 string wherever they are text,
/// intrinsic octets wherever a codec carries them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(transparent)]
#[serde(transparent)]
pub struct ByteBuffer(#[serde(serialize_with = "serialize_base64", deserialize_with = "deserialize_base64")] pub Vec<u8>);
semio_framework_dsl_record::dsl_transparent_receiving!(ByteBuffer,Vec<u8>);

/// 🔤️ The serde form of [`ByteBuffer`], the same base64 string its canonical JSON holds.
fn serialize_base64<S: serde::Serializer>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&semio_framework_value::bytes::encode_base64(bytes))
}

/// 🔤️ Reads the serde form of [`ByteBuffer`].
fn deserialize_base64<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
    semio_framework_value::bytes::decode_base64(&String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
}

impl semio_framework_value::ToValue for ByteBuffer {
    fn to_value(&self) -> semio_framework_value::DslValue { semio_framework_value::bytes::to_value(&self.0) }
    fn to_value_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<semio_framework_value::DslValue, semio_framework_value::ValueError> { semio_framework_value::bytes::to_value_controlled(&self.0, control) }
}

impl ByteBuffer {
    /// 🚫️ A list of numbers is not octets here: only intrinsic bytes and their base64 string are.
    fn refuse_list(value: &semio_framework_value::DslValue) -> Result<(), semio_framework_value::ValueError> {
        match value {
            semio_framework_value::DslValue::Array(_) => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "expected literal octets or their base64 string")),
            _ => Ok(()),
        }
    }
}

impl semio_framework_value::FromValue for ByteBuffer {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        Self::refuse_list(&value)?;
        semio_framework_value::bytes::from_value(value).map(Self)
    }
    fn from_value_controlled(value: &semio_framework_value::DslValue, control: &mut semio_framework_value::NativeDecodeControl<'_>) -> Result<Self, semio_framework_value::ValueError> {
        Self::refuse_list(value)?;
        semio_framework_value::bytes::from_value_controlled(value, control).map(Self)
    }
}

impl semio_framework_pack_json::ArtifactCanonicalJsonTree for ByteBuffer {
    fn canonical_tree_node(&self) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>, semio_framework_value::ValueError> {
        semio_framework_pack_json::ArtifactCanonicalJsonTree::canonical_tree_node(semio_framework_pack_json::ArtifactCanonicalOctets::from_ref(&self.0))
    }
    fn canonical_tree_octets(&self) -> Option<&[u8]> { Some(&self.0) }
}

impl ByteBuffer {
    pub fn from_u8_slice(values: &[u8]) -> Self { Self(values.to_vec()) }
    pub fn to_u8_vec(&self) -> Vec<u8> { self.0.clone() }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
}

impl semio_framework_dsl_record::BorrowedDslField for ByteBuffer { const SHAPE: semio_framework_dsl_record::BorrowedShape = semio_framework_dsl_record::BorrowedShape::Bytes64; }

impl semio_framework_dsl_record::DslField for ByteBuffer {
    fn shape() -> semio_framework_dsl_record::Shape { semio_framework_dsl_record::Shape::Bytes64 }
    fn shape_controlled<C: semio_framework_dsl_record::NativeSchemaControl>(control: &mut C) -> Result<semio_framework_dsl_record::Shape, semio_framework_value::ValueError> { control.checkpoint()?; Ok(semio_framework_dsl_record::Shape::Bytes64) }
    fn to_value(&self) -> semio_framework_dsl_record::FieldValue { semio_framework_dsl_record::FieldValue::Bytes64(semio_framework_value::paged::PagedBytes::try_from_slice(&self.0).unwrap_or_default()) }
    fn to_value_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<semio_framework_dsl_record::FieldValue, semio_framework_value::ValueError> { semio_framework_value::paged::PagedBytes::copy_encoded(&self.0, control).map(semio_framework_dsl_record::FieldValue::Bytes64) }
    fn from_value(value: &semio_framework_dsl_record::FieldValue) -> Result<Self, String> { match value { semio_framework_dsl_record::FieldValue::Bytes64(bytes) => Ok(Self(bytes.to_vec_owner())), _ => Err("expected literal octets".into()) } }
    fn from_value_controlled(value: &semio_framework_dsl_record::FieldValue, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Self, semio_framework_value::ValueError> { match value { semio_framework_dsl_record::FieldValue::Bytes64(bytes) => control.copy_bytes(bytes).map(Self), _ => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "expected literal octets")) } }
}
//#endregion 🔖️Buffers

#[cfg(test)]
mod receiving_tests {
    use super::*;
    use semio_framework_dsl_record::{DslField, FieldValue};

    #[derive(Debug, Default, PartialEq, serde::Serialize, serde::Deserialize, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    struct OptionalBufferLaw { value: Option<Float32Buffer> }
    #[derive(Debug, Default, PartialEq, serde::Serialize, serde::Deserialize, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    struct PointLaw { number: u64 }
    #[derive(Debug, Default, PartialEq, serde::Serialize, serde::Deserialize, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    struct OptionalPointLaw { value: Option<PointLaw> }

    fn optional_record_shapes<T: DslField + semio_framework_dsl_record::BorrowedDslField>() -> (semio_framework_dsl_record::Shape, semio_framework_dsl_record::BorrowedShape) {
        use semio_framework_dsl_record::{BorrowedShape, Shape};
        let Shape::Block(ordinary) = <Option<T> as DslField>::shape() else { panic!("optional field requires a block") };
        let Shape::Record(ordinary) = *ordinary else { panic!("optional block requires a record") };
        let ordinary = (ordinary.ordinary)();
        let BorrowedShape::Block(borrowed) = <Option<T> as semio_framework_dsl_record::BorrowedDslField>::SHAPE else { panic!("borrowed optional field requires a block") };
        let BorrowedShape::Record(borrowed) = borrowed() else { panic!("borrowed optional block requires a record") };
        let borrowed = borrowed();
        assert_eq!(ordinary.fields.len(), 1);
        assert_eq!(borrowed.fields.len(), 1);
        assert_eq!(ordinary.fields[0].id, borrowed.fields[0].id);
        assert_eq!(ordinary.fields[0].key, borrowed.fields[0].key);
        assert_eq!(ordinary.fields[0].optional, borrowed.fields[0].optional);
        (ordinary.fields.into_iter().next().unwrap().shape, borrowed.fields[0].shape)
    }

    #[test]
    fn float_buffer_variants_keep_the_neutral_block_shape() {
        fn receiving<T: semio_framework_dsl_record::receiving::owned::DslOwnedReceivingField>() {}
        receiving::<Float32Buffer>();
        assert!(!<Float32Buffer as semio_framework_dsl_record::receiving::owned::DslOwnedReceivingField>::RECEIVES_STATEMENT);
        assert!(!<Float32Buffer as semio_framework_dsl_record::DslReceivingField>::RECEIVES_STATEMENT);
        let semio_framework_dsl_record::BorrowedShape::Block(variants) = <Float32Buffer as semio_framework_dsl_record::BorrowedDslField>::SHAPE else { panic!("borrowed float buffer requires a block") };
        let semio_framework_dsl_record::BorrowedShape::Statements(variants) = variants() else { panic!("borrowed float buffer requires statements") };
        assert_eq!(variants.iter().map(|(keyword, _)| *keyword).collect::<Vec<_>>(), ["inline", "content"]);
        let rows: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/float-buffer.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let expected: Float32Buffer = serde_json::from_value(row["value"].clone()).unwrap();
            let wire = expected.to_value();
            let FieldValue::Block(inner) = &wire else { panic!("float buffer requires a block") };
            let FieldValue::Statements(statements) = inner.as_ref() else { panic!("float buffer requires statements") };
            assert_eq!(statements.len(), 1);
            assert_eq!(statements[0].0, row["keyword"].as_str().unwrap());
            assert_eq!(Float32Buffer::from_value(&wire).unwrap(), expected);
            assert_eq!(serde_json::to_value(&expected).unwrap(), row["value"]);
        }
    }

    #[test]
    fn optional_float_buffers_keep_the_borrowed_record_and_pack_round_trip() {
        use semio_framework_dsl_record::{BorrowedShape, Shape};
        assert!(matches!(optional_record_shapes::<u64>(), (Shape::UInt, BorrowedShape::UInt)));
        assert!(matches!(optional_record_shapes::<PointLaw>(), (Shape::Record(_), BorrowedShape::Record(_))));
        let (Shape::Block(ordinary), BorrowedShape::Block(borrowed)) = optional_record_shapes::<Float32Buffer>() else { panic!("optional buffer must retain its inner block") };
        assert!(matches!(*ordinary, Shape::Statements(_)));
        assert!(matches!(borrowed(), BorrowedShape::Statements(_)));
        let rows: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/optional-float-buffer.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let expected: OptionalBufferLaw = serde_json::from_value(row.clone()).unwrap();
            let spec = OptionalBufferLaw::__dsl_spec();
            let record = expected.__dsl_to_record();
            let bytes = pack::record::encode_document(&spec, &record, &Default::default()).unwrap();
            let (decoded, _) = pack::record::decode_document(&bytes, &spec, &Default::default()).unwrap();
            let actual = OptionalBufferLaw::__dsl_from_record(&decoded).unwrap();
            assert_eq!(serde_json::to_value(&actual).unwrap(), *row);
            assert_eq!(actual, expected);
        }
        let rows: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/optional-record.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let expected: OptionalPointLaw = serde_json::from_value(row.clone()).unwrap();
            let spec = OptionalPointLaw::__dsl_spec();
            let bytes = pack::record::encode_document(&spec, &expected.__dsl_to_record(), &Default::default()).unwrap();
            let (decoded, _) = pack::record::decode_document(&bytes, &spec, &Default::default()).unwrap();
            let actual = OptionalPointLaw::__dsl_from_record(&decoded).unwrap();
            assert_eq!(serde_json::to_value(&actual).unwrap(), *row);
            assert_eq!(actual, expected);
        }
    }
}
