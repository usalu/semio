//! 🪆️ Source typography leaves bind as DSL fields by delegating to the field encoding of their inner literal.
//! 🔗️ [`DrawingNamedFamily`] is `Text`, [`DrawingSourceTextSize`] is a dynamic `Value` and [`DrawingTextAffine`] is a six-float `Tuple`.
use super::{DrawingNamedFamily, DrawingSourceTextSize, DrawingTextAffine};
use semio_framework_dsl_record::{receiving::owned::invalid, BorrowedDslField, BorrowedShape, DslField, FieldValue, NativeSchemaControl, Shape};
use semio_framework_value::{DslValue, FromValue, NativeEncodeControl, ToValue, ValueError};
use semio_framework_value::native_decoding::NativeDecodeControl;

macro_rules! delegate_field {
    ($ty:ty, $inner:ty, $borrowed:expr, $to_inner:expr, $from_inner:expr) => {
        impl BorrowedDslField for $ty { const SHAPE: BorrowedShape = $borrowed; }
        impl DslField for $ty {
            fn shape() -> Shape { <$inner as DslField>::shape() }
            fn shape_controlled<C: NativeSchemaControl>(control: &mut C) -> Result<Shape, ValueError> { <$inner as DslField>::shape_controlled(control) }
            fn to_value(&self) -> FieldValue { let to_inner: fn(&Self) -> $inner = $to_inner; <$inner as DslField>::to_value(&to_inner(self)) }
            fn to_value_controlled(&self, control: &mut NativeEncodeControl<'_>) -> Result<FieldValue, ValueError> { let to_inner: fn(&Self) -> $inner = $to_inner; <$inner as DslField>::to_value_controlled(&to_inner(self), control) }
            fn from_value(value: &FieldValue) -> Result<Self, String> { let from_inner: fn($inner) -> Result<Self, ValueError> = $from_inner; from_inner(<$inner as DslField>::from_value(value)?).map_err(ValueError::into_message) }
            fn from_value_controlled(value: &FieldValue, control: &mut NativeDecodeControl<'_>) -> Result<Self, ValueError> { let from_inner: fn($inner) -> Result<Self, ValueError> = $from_inner; from_inner(<$inner as DslField>::from_value_controlled(value, control)?) }
        }
    };
}

delegate_field!(DrawingNamedFamily, String, BorrowedShape::Text, |value| value.as_str().to_owned(), DrawingNamedFamily::new);
delegate_field!(DrawingSourceTextSize, DslValue, BorrowedShape::Value, |value| ToValue::to_value(value), |value| <DrawingSourceTextSize as FromValue>::from_value(value));
delegate_field!(DrawingTextAffine, [f64; 6], <[f64; 6] as BorrowedDslField>::SHAPE, |value| value.as_array(), |value| <DrawingTextAffine as FromValue>::from_value(ToValue::to_value(&value)));

fn take_family(source: &mut Option<FieldValue>) -> Result<DrawingNamedFamily, ValueError> {
    match source {
        Some(FieldValue::Text(text)) if DrawingNamedFamily::accepts(text) => DrawingNamedFamily::new(std::mem::take(text)),
        _ => Err(invalid()),
    }
}
fn take_size(source: &mut Option<FieldValue>) -> Result<DrawingSourceTextSize, ValueError> {
    match source {
        Some(FieldValue::Value(DslValue::String(text))) if DrawingSourceTextSize::accepts_expression(text) => DrawingSourceTextSize::expression(std::mem::take(text)),
        Some(FieldValue::Value(value @ DslValue::Number(_))) => <DrawingSourceTextSize as FromValue>::from_value(value.clone()).map_err(|_| invalid()),
        _ => Err(invalid()),
    }
}
fn affine(value: &FieldValue) -> Result<DrawingTextAffine, ValueError> { <DrawingTextAffine as DslField>::from_value(value).map_err(|_| invalid()) }

semio_framework_dsl_record::dsl_owned_scalar_receiving!(move DrawingNamedFamily, take_family);
semio_framework_dsl_record::dsl_owned_scalar_receiving!(move DrawingSourceTextSize, take_size);
semio_framework_dsl_record::dsl_owned_scalar_receiving!(copy DrawingTextAffine, affine);
