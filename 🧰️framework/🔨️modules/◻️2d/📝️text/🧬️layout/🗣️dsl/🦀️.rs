//! 📐️ Fixed-arity DSL ownership for the named text affine.
use super::{DrawingNamedFamily, DrawingSourceTextSize, DrawingTextAffine, DrawingTextFamily};
use semio_framework_dsl_record::{DslField, FieldValue, NativeSchemaControl, Shape};
use semio_framework_dsl_record::native_encoding::{FieldProjectionView, projection_path_error};
use semio_framework_dsl_record::receiving::owned::{self, DslOwnedReceivingField, MappedReceiving, OwnedReceivingMap, OwnedTake};
use semio_framework_value::{NativeDecodeControl, NativeEncodeControl, RetainedAllocationEffect, RetirementDemand, ValueError, ValueRefusalKind};

impl semio_framework_dsl_record::BorrowedDslField for DrawingTextFamily { const SHAPE: semio_framework_dsl_record::BorrowedShape = semio_framework_dsl_record::BorrowedShape::Text; }
impl semio_framework_dsl_record::BorrowedDslField for DrawingNamedFamily { const SHAPE: semio_framework_dsl_record::BorrowedShape = semio_framework_dsl_record::BorrowedShape::Text; }
impl semio_framework_dsl_record::BorrowedDslField for DrawingSourceTextSize { const SHAPE: semio_framework_dsl_record::BorrowedShape = semio_framework_dsl_record::BorrowedShape::Value; }
impl semio_framework_dsl_record::BorrowedDslField for DrawingTextAffine { const SHAPE: semio_framework_dsl_record::BorrowedShape = <[f64; 6] as semio_framework_dsl_record::BorrowedDslField>::SHAPE; }

fn affine([a, b, c, d, e, f]: [f64; 6]) -> DrawingTextAffine { DrawingTextAffine { a, b, c, d, e, f } }

pub struct SourceSizeMap;

impl OwnedReceivingMap<semio_framework_value::DslValue> for SourceSizeMap {
    type Output = DrawingSourceTextSize;
    fn map_demand(_: &semio_framework_value::DslValue) -> Result<RetirementDemand, ValueError> { Ok(owned::payload::<DrawingSourceTextSize>()) }
    fn map_work_demand(input: &semio_framework_value::DslValue) -> Result<u64, ValueError> { Ok(input.as_str().map_or(1, |text| text.len().min(4096) as u64 * 4 + 1)) }
    fn map_into(input: &mut Option<semio_framework_value::DslValue>, output: &mut Option<DrawingSourceTextSize>, effect: &mut RetainedAllocationEffect<'_>) -> OwnedTake {
        use semio_framework_value::DslValue;
        let Some(value) = input.as_ref().filter(|_| output.is_none()) else { return owned::done(effect, Err(owned::invariant())) };
        let demand = owned::payload::<DrawingSourceTextSize>();
        if !owned::admits(effect, demand) { return owned::idle(effect); }
        let work = value.as_str().map_or(1, |text| text.len().min(4096) as u64 * 4 + 1);
        match effect.remaining_work_units() { Ok(remaining) if remaining < work => return owned::idle(effect), Err(error) => return owned::done(effect, Err(error)), _ => {} }
        let result = effect.performed(work).and_then(|performed| {
            if !performed { return Err(ValueError::new(ValueRefusalKind::WorkLimit, "source size mapping exceeds work grant")); }
            if let Some(text) = input.as_ref().and_then(|value| value.as_str()) { if !super::source::valid_text(text) { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "invalid source text size")); } }
            let size = match input.as_mut().ok_or_else(owned::invariant)? {
                DslValue::String(text) => DrawingSourceTextSize::expression(std::mem::take(text))?,
                value => DrawingSourceTextSize::unitless(value.as_f64().ok_or_else(|| ValueError::new(ValueRefusalKind::InvalidValue, "invalid source text size"))?)?,
            };
            *output = Some(size);
            Ok(owned::receipt(demand))
        });
        owned::done(effect, result)
    }
}

impl DslOwnedReceivingField for DrawingSourceTextSize {
    type Cursor = MappedReceiving<semio_framework_value::DslValue, SourceSizeMap>;
    fn receiving_cursor() -> Self::Cursor { Self::Cursor::new() }
}

impl DslField for DrawingSourceTextSize {
    fn projection_view(&self, path: &[usize]) -> Result<FieldProjectionView<'_>, ValueError> {
        if !path.is_empty() { return Err(projection_path_error()); }
        Ok(match self.as_unitless() { Some(value) => FieldProjectionView::IntrinsicNumber(semio_framework_value::Number::Float(value)), None => FieldProjectionView::IntrinsicText(self.as_expression().expect("source expression")) })
    }
    fn shape() -> Shape { Shape::Value }
    fn shape_controlled<C: NativeSchemaControl>(control: &mut C) -> Result<Shape, ValueError> { control.checkpoint()?; Ok(Shape::Value) }
    fn to_value(&self) -> FieldValue { FieldValue::Value(semio_framework_value::ToValue::to_value(self)) }
    fn to_value_controlled(&self, control: &mut NativeEncodeControl<'_>) -> Result<FieldValue, ValueError> { semio_framework_value::ToValue::to_value_controlled(self, control).map(FieldValue::Value) }
    fn from_value(value: &FieldValue) -> Result<Self, String> {
        let FieldValue::Value(value) = value else { return Err("expected source text size".into()) };
        <Self as semio_framework_value::FromValue>::from_value(value.clone()).map_err(|error| error.to_string())
    }
    fn from_value_controlled(value: &FieldValue, control: &mut NativeDecodeControl<'_>) -> Result<Self, ValueError> {
        let FieldValue::Value(value) = value else { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "expected source text size")) };
        <Self as semio_framework_value::FromValue>::from_value_controlled(value, control)
    }
}

pub struct NamedFamilyMap;

impl OwnedReceivingMap<String> for NamedFamilyMap {
    type Output = DrawingNamedFamily;
    fn map_demand(_: &String) -> Result<RetirementDemand, ValueError> { Ok(owned::payload::<DrawingNamedFamily>()) }
    fn map_work_demand(input: &String) -> Result<u64, ValueError> { Ok(input.len().min(4096) as u64 * 4 + 1) }
    fn map_into(input: &mut Option<String>, output: &mut Option<DrawingNamedFamily>, effect: &mut RetainedAllocationEffect<'_>) -> OwnedTake {
        let Some(text) = input.as_ref().filter(|_| output.is_none()) else { return owned::done(effect, Err(owned::invariant())) };
        let demand = owned::payload::<DrawingNamedFamily>();
        if !owned::admits(effect, demand) { return owned::idle(effect); }
        let work = text.len().min(4096) as u64 * 4 + 1;
        match effect.remaining_work_units() { Ok(remaining) if remaining < work => return owned::idle(effect), Err(error) => return owned::done(effect, Err(error)), _ => {} }
        let result = effect.performed(work).and_then(|performed| {
            if !performed { return Err(ValueError::new(ValueRefusalKind::WorkLimit, "source family mapping exceeds work grant")); }
            if !input.as_ref().is_some_and(|text| super::source::valid_text(text)) { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "invalid source font family")); }
            *output = Some(DrawingNamedFamily::new(input.take().ok_or_else(owned::invariant)?)?);
            Ok(owned::receipt(demand))
        });
        owned::done(effect, result)
    }
}

impl DslOwnedReceivingField for DrawingNamedFamily {
    type Cursor = MappedReceiving<String, NamedFamilyMap>;
    fn receiving_cursor() -> Self::Cursor { Self::Cursor::new() }
}

impl DslField for DrawingNamedFamily {
    fn projection_view(&self, path: &[usize]) -> Result<FieldProjectionView<'_>, ValueError> {
        if !path.is_empty() { return Err(projection_path_error()); }
        Ok(FieldProjectionView::Text(self.as_str()))
    }
    fn shape() -> Shape { Shape::Text }
    fn shape_controlled<C: NativeSchemaControl>(control: &mut C) -> Result<Shape, ValueError> { control.checkpoint()?; Ok(Shape::Text) }
    fn to_value(&self) -> FieldValue { FieldValue::Text(self.as_str().into()) }
    fn to_value_controlled(&self, control: &mut NativeEncodeControl<'_>) -> Result<FieldValue, ValueError> { control.step()?; Ok(FieldValue::Text(control.copy_text(self.as_str())?)) }
    fn from_value(value: &FieldValue) -> Result<Self, String> {
        let FieldValue::Text(text) = value else { return Err("expected source font family".into()) };
        Self::new(text.clone()).map_err(|error| error.to_string())
    }
    fn from_value_controlled(value: &FieldValue, control: &mut NativeDecodeControl<'_>) -> Result<Self, ValueError> {
        control.step()?;
        let FieldValue::Text(text) = value else { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "expected source font family")) };
        if text.len() > 4096 { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "invalid source font family")); }
        for _ in 0..4 { for _ in text.as_bytes() { control.step()?; } }
        if !super::source::valid_text(text) { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "invalid source font family")); }
        Self::new(control.copy_text(text)?)
    }
}

pub struct TextFamilyMap;

impl OwnedReceivingMap<String> for TextFamilyMap {
    type Output = DrawingTextFamily;
    fn map_demand(_: &String) -> Result<RetirementDemand, ValueError> { Ok(owned::payload::<DrawingTextFamily>()) }
    fn map_into(input: &mut Option<String>, output: &mut Option<DrawingTextFamily>, effect: &mut RetainedAllocationEffect<'_>) -> OwnedTake {
        let Some(text) = input.as_ref().filter(|_| output.is_none()) else { return owned::done(effect, Err(owned::invariant())) };
        let Some(family) = DrawingTextFamily::parse(text) else { return owned::done(effect, Err(ValueError::new(ValueRefusalKind::InvalidValue, "unsupported authored font family"))) };
        let demand = owned::payload::<DrawingTextFamily>();
        if !owned::admits(effect, demand) { return owned::idle(effect); }
        let result = effect.performed(1).and_then(|performed| {
            if !performed { return Err(ValueError::new(ValueRefusalKind::WorkLimit, "text family mapping exceeds work grant")); }
            *output = Some(family);
            Ok(owned::receipt(demand))
        });
        owned::done(effect, result)
    }
}

impl DslOwnedReceivingField for DrawingTextFamily {
    type Cursor = MappedReceiving<String, TextFamilyMap>;
    fn receiving_cursor() -> Self::Cursor { Self::Cursor::new() }
}

impl DslField for DrawingTextFamily {
    fn projection_view(&self, path: &[usize]) -> Result<FieldProjectionView<'_>, ValueError> {
        if !path.is_empty() { return Err(projection_path_error()); }
        Ok(FieldProjectionView::Text(self.as_str()))
    }
    fn shape() -> Shape { Shape::Text }
    fn shape_controlled<C: NativeSchemaControl>(control: &mut C) -> Result<Shape, ValueError> { control.checkpoint()?; Ok(Shape::Text) }
    fn to_value(&self) -> FieldValue { FieldValue::Text(self.as_str().into()) }
    fn to_value_controlled(&self, control: &mut NativeEncodeControl<'_>) -> Result<FieldValue, ValueError> { control.step()?; Ok(FieldValue::Text(control.copy_text(self.as_str())?)) }
    fn from_value(value: &FieldValue) -> Result<Self, String> {
        let FieldValue::Text(text) = value else { return Err("expected text family".into()) };
        Self::parse(text).ok_or_else(|| "unsupported authored font family".into())
    }
    fn from_value_controlled(value: &FieldValue, control: &mut NativeDecodeControl<'_>) -> Result<Self, ValueError> {
        control.step()?;
        let FieldValue::Text(text) = value else { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "expected text family")) };
        Self::parse(text).ok_or_else(|| ValueError::new(ValueRefusalKind::InvalidValue, "unsupported authored font family"))
    }
}

pub struct TextAffineMap;

impl OwnedReceivingMap<[f64; 6]> for TextAffineMap {
    type Output = DrawingTextAffine;
    fn map_demand(_: &[f64; 6]) -> Result<RetirementDemand, ValueError> { Ok(owned::payload::<DrawingTextAffine>()) }
    fn map_into(input: &mut Option<[f64; 6]>, output: &mut Option<DrawingTextAffine>, effect: &mut RetainedAllocationEffect<'_>) -> OwnedTake {
        let Some(numbers) = input.as_ref().filter(|_| output.is_none()) else { return owned::done(effect, Err(owned::invariant())) };
        if numbers.iter().any(|number| !number.is_finite()) { return owned::done(effect, Err(ValueError::new(ValueRefusalKind::InvalidValue, "non-finite text affine"))); }
        let demand = owned::payload::<DrawingTextAffine>();
        if !owned::admits(effect, demand) { return owned::idle(effect); }
        let result = effect.performed(1).and_then(|performed| {
            if !performed { return Err(ValueError::new(ValueRefusalKind::WorkLimit, "text affine mapping exceeds work grant")); }
            *output = Some(affine(*numbers));
            Ok(owned::receipt(demand))
        });
        owned::done(effect, result)
    }
}

impl DslOwnedReceivingField for DrawingTextAffine {
    type Cursor = MappedReceiving<[f64; 6], TextAffineMap>;
    fn receiving_cursor() -> Self::Cursor { Self::Cursor::new() }
}

impl DslField for DrawingTextAffine {
    fn projection_view(&self, path: &[usize]) -> Result<FieldProjectionView<'_>, ValueError> {
        if path.is_empty() { return Ok(FieldProjectionView::Tuple(6)); }
        if path.len() != 1 { return Err(projection_path_error()); }
        match path[0] { 0 => Ok(FieldProjectionView::Float(self.a)), 1 => Ok(FieldProjectionView::Float(self.b)), 2 => Ok(FieldProjectionView::Float(self.c)), 3 => Ok(FieldProjectionView::Float(self.d)), 4 => Ok(FieldProjectionView::Float(self.e)), 5 => Ok(FieldProjectionView::Float(self.f)), _ => Err(projection_path_error()) }
    }
    fn shape() -> Shape { <[f64; 6] as DslField>::shape() }
    fn shape_controlled<C: NativeSchemaControl>(control: &mut C) -> Result<Shape, ValueError> { <[f64; 6] as DslField>::shape_controlled(control) }
    fn to_value(&self) -> FieldValue { DslField::to_value(&self.as_array()) }
    fn to_value_controlled(&self, control: &mut NativeEncodeControl<'_>) -> Result<FieldValue, ValueError> { DslField::to_value_controlled(&self.as_array(), control) }
    fn from_value(value: &FieldValue) -> Result<Self, String> {
        let numbers = <[f64; 6] as DslField>::from_value(value)?;
        if numbers.iter().any(|number| !number.is_finite()) { return Err("non-finite text affine".into()); }
        Ok(affine(numbers))
    }
    fn from_value_controlled(value: &FieldValue, control: &mut NativeDecodeControl<'_>) -> Result<Self, ValueError> {
        let numbers = <[f64; 6] as DslField>::from_value_controlled(value, control)?;
        if numbers.iter().any(|number| !number.is_finite()) { return Err(ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "non-finite text affine")); }
        Ok(affine(numbers))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn affine_dsl_is_the_exact_six_number_tuple() {
        let value = DrawingTextAffine { a: 2.0, b: 0.0, c: 1.0, d: 3.0, e: 5.0, f: 6.0 };
        let encoded = DslField::to_value(&value);
        assert_eq!(encoded, DslField::to_value(&[2.0, 0.0, 1.0, 3.0, 5.0, 6.0]));
        assert_eq!(DrawingTextAffine::from_value(&encoded).unwrap(), value);
        assert!(DrawingTextAffine::from_value(&DslField::to_value(&[1.0, 2.0])).is_err());
        assert_eq!(TextAffineMap::map_demand(&value.as_array()).unwrap().copy_bytes, std::mem::size_of::<DrawingTextAffine>());
    }
    #[test]
    fn family_dsl_requires_catalog_identity() {
        let value = DrawingTextFamily::KellySlab;
        let encoded = DslField::to_value(&value);
        assert_eq!(encoded, FieldValue::Text("Kelly Slab".into()));
        assert_eq!(<DrawingTextFamily as DslField>::from_value(&encoded).unwrap(), value);
        assert!(<DrawingTextFamily as DslField>::from_value(&FieldValue::Text("Unknown".into())).is_err());
        assert_eq!(NamedFamilyMap::map_work_demand(&"abc".into()).unwrap(), 13);
    }
    #[test]
    fn source_size_dsl_preserves_numeric_and_expression_forms() {
        for value in [DrawingSourceTextSize::unitless(0.0).unwrap(), DrawingSourceTextSize::expression("125%".into()).unwrap()] {
            let encoded = DslField::to_value(&value);
            assert_eq!(<DrawingSourceTextSize as DslField>::from_value(&encoded).unwrap(), value);
        }
    }
}
