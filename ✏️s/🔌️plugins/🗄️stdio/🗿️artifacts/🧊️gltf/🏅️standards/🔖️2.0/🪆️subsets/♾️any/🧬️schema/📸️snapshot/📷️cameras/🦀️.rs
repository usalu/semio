//! 📷️ Cameras of the glTF snapshot: the orthographic and perspective projections, the projection enum, the camera and their value codecs. See [`super`].

use super::present_json;
use super::source_form_and_json::GltfJson;
use semio_framework_value::{DslValue, FromValue, NativeEncodeControl, ToValue, ValueError, ValueRefusalKind};
#[cfg(any(test, feature = "testing"))]
use serde::{Deserialize, Serialize};

//#region 🔖️Camera
/// 📷️ `cameras[i].orthographic` (§5.10.1).
#[derive(semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[cfg_attr(any(test, feature = "testing"), derive(Serialize, Deserialize))]
#[cfg_attr(any(test, feature = "testing"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_value::NativeReceive)]
pub struct GltfOrthographic {
    pub xmag: f64,
    pub ymag: f64,
    pub zfar: f64,
    pub znear: f64,
    #[cfg_attr(any(test, feature = "testing"), serde(default, skip_serializing_if = "Option::is_none"))]
    #[value(default, skip_serializing_if = "Option::is_none", with = "present_json", serialize_controlled_with = "present_json::to_value_controlled", native_receive_with = "super::presence::GltfJsonPresence")]
    pub extensions: Option<GltfJson>,
    #[cfg_attr(any(test, feature = "testing"), serde(default, skip_serializing_if = "Option::is_none"))]
    #[value(default, skip_serializing_if = "Option::is_none", with = "present_json", serialize_controlled_with = "present_json::to_value_controlled", native_receive_with = "super::presence::GltfJsonPresence")]
    pub extras: Option<GltfJson>,
}

/// 📷️ `cameras[i].perspective` (§5.10.2).
#[derive(semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[cfg_attr(any(test, feature = "testing"), derive(Serialize, Deserialize))]
#[cfg_attr(any(test, feature = "testing"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_value::NativeReceive)]
pub struct GltfPerspective {
    #[cfg_attr(any(test, feature = "testing"), serde(default, skip_serializing_if = "Option::is_none", rename = "aspectRatio"))]
    #[value(default, skip_serializing_if = "Option::is_none", rename = "aspectRatio")]
    pub aspect_ratio: Option<f64>,
    pub yfov: f64,
    #[cfg_attr(any(test, feature = "testing"), serde(default, skip_serializing_if = "Option::is_none"))]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub zfar: Option<f64>,
    pub znear: f64,
    #[cfg_attr(any(test, feature = "testing"), serde(default, skip_serializing_if = "Option::is_none"))]
    #[value(default, skip_serializing_if = "Option::is_none", with = "present_json", serialize_controlled_with = "present_json::to_value_controlled", native_receive_with = "super::presence::GltfJsonPresence")]
    pub extensions: Option<GltfJson>,
    #[cfg_attr(any(test, feature = "testing"), serde(default, skip_serializing_if = "Option::is_none"))]
    #[value(default, skip_serializing_if = "Option::is_none", with = "present_json", serialize_controlled_with = "present_json::to_value_controlled", native_receive_with = "super::presence::GltfJsonPresence")]
    pub extras: Option<GltfJson>,
}

/// 🔀️ A camera is EITHER `perspective` OR `orthographic` (§5.10) -- modeled as a tagged union on
/// the sibling `type` string field.
#[derive(semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[derive(semio_framework_value::NativeReceive)]
#[value(tag = "type", rename_all = "camelCase")]
pub enum GltfCameraProjection {
    #[value(content = "perspective")]
    Perspective(GltfPerspective),
    #[value(content = "orthographic")]
    Orthographic(GltfOrthographic),
}

/// 📷️ `cameras[i]` (§5.10).
#[derive(semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, Clone, Debug, PartialEq)]
#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[derive(semio_framework_value::NativeReceive)]
pub struct GltfCamera {
    #[value(flatten)]
    pub projection: GltfCameraProjection,
    pub name: Option<String>,
    #[value(native_receive_with = "super::presence::GltfJsonPresence")]
    pub extensions: Option<GltfJson>,
    #[value(native_receive_with = "super::presence::GltfJsonPresence")]
    pub extras: Option<GltfJson>,
}

fn take_field(entries: &mut [(String, DslValue)], name: &str) -> Option<DslValue> {
    entries.iter_mut().find(|(key, _)| key == name).map(|(_, value)| std::mem::replace(value, DslValue::Null))
}

impl GltfCameraProjection {
    fn from_fields(entries: &mut [(String, DslValue)]) -> Result<Self, ValueError> {
        let invalid = |message| ValueError::literal(ValueRefusalKind::InvalidValue, message);
        let Some(kind) = take_field(entries, "type") else { return Err(invalid("missing field `type`")); };
        let DslValue::String(kind) = kind else { return Err(invalid("camera.type must be a string")); };
        match kind.as_str() {
            "perspective" => {
                let payload = take_field(entries, "perspective").ok_or_else(|| invalid("missing field `perspective`"))?;
                GltfPerspective::from_value(payload).map(Self::Perspective)
            }
            "orthographic" => {
                let payload = take_field(entries, "orthographic").ok_or_else(|| invalid("missing field `orthographic`"))?;
                GltfOrthographic::from_value(payload).map(Self::Orthographic)
            }
            _ => Err(invalid("camera.type must be 'perspective' or 'orthographic'")),
        }
    }
}

impl FromValue for GltfCameraProjection {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        Self::from_fields(&mut DslValue::into_object(value)?)
    }
}

impl GltfCamera {
    fn optional_fields(&self) -> impl Iterator<Item = (&'static str, &dyn ToValue)> {
        [
            self.name.as_ref().map(|value| ("name", value as &dyn ToValue)),
            self.extensions.as_ref().map(|value| ("extensions", value as &dyn ToValue)),
            self.extras.as_ref().map(|value| ("extras", value as &dyn ToValue)),
        ].into_iter().flatten()
    }
}

impl ToValue for GltfCamera {
    fn to_value(&self) -> DslValue {
        let mut entries = match self.projection.to_value() {
            DslValue::Object(entries) => entries,
            other => vec![("projection".to_owned(), other)],
        };
        entries.extend(self.optional_fields().map(|(key, value)| (key.to_owned(), value.to_value())));
        DslValue::Object(entries)
    }

    fn to_value_controlled(&self, control: &mut NativeEncodeControl<'_>) -> Result<DslValue, ValueError> {
        control.scoped_depth(64, |control| control.scoped_stage(|control| {
            let count = self.optional_fields().count();
            control.begin_stage(1 + count)?;
            let mut entries = DslValue::object_encoding_controlled(2 + count, control)?;
            let projection = self.projection.to_value_controlled(control)?;
            DslValue::flatten_encoding_controlled(entries.get_mut(), projection, control)?;
            control.step()?;
            for (key, value) in self.optional_fields() {
                let value = value.to_value_controlled(control)?;
                DslValue::push_encoding_controlled(entries.get_mut(), key, value, control)?;
                control.step()?;
            }
            Ok(DslValue::Object(entries.take()))
        }))
    }
}

impl FromValue for GltfCamera {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        let mut entries = DslValue::into_object(value)?;
        let projection = GltfCameraProjection::from_fields(&mut entries)?;
        let name = take_field(&mut entries, "name").map(FromValue::from_value).transpose()?.flatten();
        let extensions = take_field(&mut entries, "extensions").map(present_json::from_value).transpose()?.flatten();
        let extras = take_field(&mut entries, "extras").map(present_json::from_value).transpose()?.flatten();
        Ok(GltfCamera { projection, name, extensions, extras })
    }
}
//#endregion 🔖️Camera
