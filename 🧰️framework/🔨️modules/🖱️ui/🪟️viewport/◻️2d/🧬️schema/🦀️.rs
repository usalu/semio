use semio_framework_value::{DslValue, FromValue, ToValue, ValueError};

/// 🪟️ Two-dimensional navigation retained by one concrete window instance.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::SnapshotProjection, semio_framework_value_derive::NativeReceive)]
#[value(by_value_projection)]
#[retained_clone(bitwise)]
pub struct Viewport2d {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

impl<'de> serde::Deserialize<'de> for Viewport2d {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Viewport2dVisitor;

        impl<'de> serde::de::Visitor<'de> for Viewport2dVisitor {
            type Value = Viewport2d;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.write_str("a Viewport2d object") }

            fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let (mut x, mut y, mut zoom) = (None, None, None);
                while let Some(field) = map.next_key::<String>()? {
                    match field.as_str() {
                        "x" => {
                            if x.is_some() { return Err(serde::de::Error::duplicate_field("x")); }
                            x = Some(map.next_value()?);
                        }
                        "y" => {
                            if y.is_some() { return Err(serde::de::Error::duplicate_field("y")); }
                            y = Some(map.next_value()?);
                        }
                        "zoom" => {
                            if zoom.is_some() { return Err(serde::de::Error::duplicate_field("zoom")); }
                            zoom = Some(map.next_value()?);
                        }
                        _ => return Err(serde::de::Error::unknown_field(&field, &["x", "y", "zoom"])),
                    }
                }
                let viewport = Viewport2d {
                    x: x.ok_or_else(|| serde::de::Error::missing_field("x"))?,
                    y: y.ok_or_else(|| serde::de::Error::missing_field("y"))?,
                    zoom: zoom.ok_or_else(|| serde::de::Error::missing_field("zoom"))?,
                };
                viewport.validate().map_err(serde::de::Error::custom)?;
                Ok(viewport)
            }
        }

        deserializer.deserialize_map(Viewport2dVisitor)
    }
}

/// 🧲️ Missing native navigation is the identity view.
impl semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValue for Viewport2d{
 fn default_demand()->semio_framework_value::RetirementDemand{semio_framework_value_native_owned::native_decoding::owned::tree::fixed(3*std::mem::size_of::<f64>())}
 fn default_work_demand()->Result<u64,semio_framework_value::ValueError>{Ok(1)}
 fn admit_default<'reply>(output:&mut Option<Self>,effect:&mut ::semio_framework_value::RetainedAllocationEffect<'_>,reply: ::semio_framework_value_native_owned::native_decoding::OriginalEffectReply<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>)->Result<::semio_framework_value_native_owned::native_decoding::OriginalEffectReplyComplete<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>,::semio_framework_value::ValueError>{::semio_framework_value_native_owned::native_decoding::owned::native_admit_default(output,<Self as ::semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValue>::default_demand(),||Self{x:0.0,y:0.0,zoom:1.0},effect,reply)}
fn recover_default<'reply>(_:&mut Option<Self>,_:&mut ::semio_framework_value::RetainedAllocationEffect<'_>,reply: ::semio_framework_value_native_owned::native_decoding::OriginalEffectReply<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>)->Result<::semio_framework_value_native_owned::native_decoding::OriginalEffectReplyComplete<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>,::semio_framework_value::ValueError>{Ok(reply.pending())}
}
impl semio_framework_value_native_owned::native_decoding::owned::NativeDefault for Viewport2d{type Cursor=semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValueCursor<Self>;fn default_cursor()->Self::Cursor{semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValueCursor::new()}}


impl Viewport2d {
    pub fn validate(&self) -> Result<(), ValueError> {
        crate::finite(self.x, "x")?;
        crate::finite(self.y, "y")?;
        crate::zoom(self.zoom)
    }
}

impl Default for Viewport2d {
    fn default() -> Self { Self { x: 0.0, y: 0.0, zoom: 1.0 } }
}

impl ToValue for Viewport2d {
    fn to_value(&self) -> DslValue {
        DslValue::object([("x".into(), self.x.to_value()), ("y".into(), self.y.to_value()), ("zoom".into(), self.zoom.to_value())])
    }
}

impl semio_framework_pack_json::ArtifactCanonicalJsonTree for Viewport2d {
    fn canonical_tree_node(&self)->Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>,ValueError>{self.validate()?;Ok(semio_framework_pack_json::ArtifactCanonicalJsonNode::Object(3))}
    fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn semio_framework_pack_json::ArtifactCanonicalJsonTree,ValueError>{match ordinal{0=>Ok(&self.x),1=>Ok(&self.y),2=>Ok(&self.zoom),_=>Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"viewport canonical child ordinal is absent"))}}
    fn canonical_tree_key(&self,ordinal:usize)->Result<semio_framework_pack_json::ArtifactCanonicalJsonText<'_>,ValueError>{["x","y","zoom"].get(ordinal).map(|key|(*key).into()).ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"viewport canonical key ordinal is absent"))}
}

impl FromValue for Viewport2d {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        let mut entries = crate::fields(value, &["x", "y", "zoom"])?;
        let pose = Self { x: crate::take(&mut entries, "x")?, y: crate::take(&mut entries, "y")?, zoom: crate::take(&mut entries, "zoom")? };
        pose.validate()?;
        Ok(pose)
    }
}
