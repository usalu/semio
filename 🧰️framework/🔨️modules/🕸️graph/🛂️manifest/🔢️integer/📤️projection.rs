//! 🌊️ Indexed borrowed wire text for graph scalars.
use super::PropertyValue;
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_framework_dsl_record::native_encoding::{IndexedText, TextReadView};

/// 🔎️ Borrows the original scalar as a stable wire-text source.
pub(super) fn view(value: &PropertyValue) -> Result<TextReadView<'_>, ValueError> {
    let source = match value {
        PropertyValue::String(text) if text.starts_with(super::integer_comparison::wire::PROPERTY_WIRE_PREFIX) => IndexedText::prefixed("~semio.property/v1~s:", text, usize::MAX)?,
        PropertyValue::String(text) => IndexedText::prefixed("", text, usize::MAX)?,
        PropertyValue::Integer(text) => IndexedText::decimal("~semio.property/v1~i:", text, usize::MAX)?,
        PropertyValue::Ref(text) => IndexedText::prefixed("~semio.property/v1~r:", text, usize::MAX)?,
        PropertyValue::Bytes(bytes) => IndexedText::base64("~semio.property/v1~b:", bytes, usize::MAX)?,
        _ => return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "invalid graph scalar wire text")),
    };
    Ok(TextReadView::from_indexed(source))
}

#[cfg(test)]
mod tests {
 use super::*;
 use semio_framework_dsl_record::{DslField, NativeEncodeControl, native_encoding::{FieldProjectionView,RetainedFieldProjection}};
 use semio_framework_value::{DslValue, ToValue};
 #[test]
 fn ordinary_string_stays_unescaped_in_both_source_and_field() {
  let value=PropertyValue::String("hello".into());
  let FieldProjectionView::IntrinsicText(text)=value.projection_view(&[]).unwrap() else {panic!("ordinary text must remain intrinsic")};assert_eq!(text,"hello");
  let source=view(&value).unwrap().as_indexed().unwrap();let bytes=(0..source.len()).map(|index|source.byte_at(index).unwrap().unwrap()).collect::<Vec<_>>();assert_eq!(bytes,b"hello");
 }
 #[test]
 fn actual_property_scalars_project_through_bounded_indexed_wire() {
  for value in [PropertyValue::Integer("-9007199254740993".into()),PropertyValue::Ref("asset:/雪\0end".into()),PropertyValue::Bytes(vec![0,1,254,255]),PropertyValue::String("~semio.property/v1~i:1".into())] {
   let DslValue::String(expected)=value.to_value() else {panic!("scalar")};
   let FieldProjectionView::IntrinsicTextSource(source)=value.projection_view(&[]).unwrap() else {panic!("indexed source")};
   let source=source.as_indexed().unwrap();let mut bytes=Vec::new();for index in 0..source.len(){bytes.push(source.byte_at(index).unwrap().unwrap())}assert_eq!(bytes,expected.as_bytes());
   let mut cursor=RetainedFieldProjection::new(&value);let mut accept=|_|true;let mut control=NativeEncodeControl::new(100000,&mut accept);let projected=loop{if let Some(value)=cursor.step(&value,1,&mut control).unwrap(){break value}};
   assert_eq!(projected,semio_framework_dsl_record::FieldValue::Value(DslValue::String(expected)));
  }
 }
}
