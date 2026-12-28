//! 🛬️ Exact typed recipient for the bounded Block 5D geometry wire.

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner=semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GeometryWord {
    pub bits: String,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner=semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GeometryPart {
    pub id: String,
    pub name: String,
    pub label: String,
    pub description: String,
    #[value(required)]
    pub icon: Option<String>,
    #[value(required)]
    pub unit: Option<String>,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner=semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Geometry2d {
    #[value(required)]
    pub shape: Option<String>,
    #[value(required)]
    pub radius: Option<GeometryWord>,
    #[value(required)]
    pub width: Option<GeometryWord>,
    #[value(required)]
    pub height: Option<GeometryWord>,
    #[value(required)]
    pub color: Option<String>,
    #[value(required)]
    pub icon_kind: Option<String>,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner=semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Geometry3d {
    #[value(required)]
    pub orientation: Option<[GeometryWord; 4]>,
    #[value(required)]
    pub scale: Option<[GeometryWord; 3]>,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner=semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GeometryGrip {
    pub id: String,
    pub grip_kind: String,
    pub angle: GeometryWord,
    pub radius2d: GeometryWord,
    pub position: [GeometryWord; 3],
    pub direction: [GeometryWord; 3],
    pub radius3d: GeometryWord,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner=semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GeometryGripKind {
    pub id: String,
    pub name: String,
    pub label: String,
    pub color: String,
    pub default_rope_kind: String,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner=semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GeometryRepresentation {
    pub id: String,
    pub name: String,
    #[value(required)]
    pub url: Option<String>,
    pub tags: Vec<String>,
    #[value(required)]
    pub lod: Option<String>,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner=semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GeometryWire {
    pub schema: String,
    pub part_kind: GeometryPart,
    pub presentation2d: Geometry2d,
    pub presentation3d: Geometry3d,
    pub grips: Vec<GeometryGrip>,
    pub grip_kinds: Vec<GeometryGripKind>,
    pub representations: Vec<GeometryRepresentation>,
}

impl GeometryWord {
    /// 🔢️ Decodes one finite IEEE 754 word without changing its bits.
    pub fn number(&self) -> Result<f64, &'static str> {
        let digits = self.bits.as_bytes();
        if digits.len() != 16 || !digits.iter().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(c)) { return Err("invalid-binary64"); }
        let bits = u64::from_str_radix(&self.bits, 16).map_err(|_| "invalid-binary64")?;
        let value = f64::from_bits(bits);
        if !value.is_finite() { return Err("nonfinite-binary64"); }
        Ok(value)
    }
}

fn text(value: &str, required: bool) -> Result<(), &'static str> {
    if value.len() > super::codec::MAX_TEXT_BYTES { return Err("string-budget-exceeded"); }
    if required && value.is_empty() { return Err("empty-identity"); }
    Ok(())
}
fn optional_text(value: &Option<String>, required: bool) -> Result<(), &'static str> {
    if let Some(value) = value { text(value, required)?; }
    Ok(())
}
fn optional_word(value: &Option<GeometryWord>) -> Result<(), &'static str> {
    if let Some(value) = value { value.number()?; }
    Ok(())
}

impl GeometryWire {
    /// 🛡️ Checks source profile, byte limits, exact finite words and all identity relationships.
    pub fn validate(&self, encoded_bytes: usize) -> Result<(), &'static str> {
        if encoded_bytes > super::codec::MAX_BYTES { return Err("encoded-budget-exceeded"); }
        if self.schema != super::codec::SCHEMA { return Err("foreign-schema"); }
        let part=&self.part_kind;
        text(&part.id,true)?;
        for value in [&part.name,&part.label,&part.description] { text(value,false)?; }
        optional_text(&part.icon,true)?; optional_text(&part.unit,true)?;
        let planar=&self.presentation2d;
        for value in [&planar.shape,&planar.color,&planar.icon_kind] { optional_text(value,false)?; }
        for value in [&planar.radius,&planar.width,&planar.height] { optional_word(value)?; }
        if let Some(values)=&self.presentation3d.orientation { for value in values { value.number()?; } }
        if let Some(values)=&self.presentation3d.scale { for value in values { value.number()?; } }
        if self.grips.len() > super::codec::MAX_ROWS || self.grip_kinds.len() > super::codec::MAX_ROWS { return Err("row-budget-exceeded"); }
        if self.representations.len() > super::codec::MAX_REPRESENTATION_ITEMS { return Err("representation-budget-exceeded"); }
        for (index, row) in self.representations.iter().enumerate() {
            text(&row.id, true)?;
            text(&row.name, false)?;
            text(&row.description, false)?;
            optional_text(&row.lod, false)?;
            if self.representations[..index].iter().any(|previous| previous.id == row.id) { return Err("duplicate-representation-id"); }
            if let Some(url) = row.url.as_deref() { super::codec::representation_url(url)?; }
            if row.tags.len() > super::codec::MAX_REPRESENTATION_ITEMS { return Err("representation-budget-exceeded"); }
            for tag in &row.tags { text(tag, false)?; }
        }
        for (index,kind) in self.grip_kinds.iter().enumerate() {
            text(&kind.id,true)?;
            for value in [&kind.name,&kind.label,&kind.color] { text(value,false)?; }
            if !kind.default_rope_kind.is_empty() { return Err("rope-kind-unresolved"); }
            if self.grip_kinds[..index].iter().any(|other| other.id==kind.id) { return Err("duplicate-grip-kind-id"); }
        }
        for (index,grip) in self.grips.iter().enumerate() {
            text(&grip.id,true)?; text(&grip.grip_kind,true)?;
            if self.grips[..index].iter().any(|other| other.id==grip.id) { return Err("duplicate-grip-id"); }
            if !self.grip_kinds.iter().any(|kind| kind.id==grip.grip_kind) { return Err("unresolved-grip-kind"); }
            grip.angle.number()?;grip.radius2d.number()?;grip.radius3d.number()?;
            for value in grip.position.iter().chain(grip.direction.iter()) { value.number()?; }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_wire_matches_golden_and_requires_nullable_members() {
        fn original_recipient<T: semio_framework_value::native_decoding::NativeReceive<semio_framework_value::DslValue> + semio_framework_pack_json::ArtifactCanonicalJsonTree + semio_framework_value::RetireOwned + Sync>() {}
        original_recipient::<GeometryWire>();
        let fixture=semio_framework_pack_json::parse(include_str!("../../../../../../../../../../../../🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json"),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let raw=fixture["wire"].to_string();
        let typed:GeometryWire=semio_framework_pack_json::from_json_str(&raw,semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        typed.validate(raw.len()).unwrap();
        assert_eq!(typed.presentation2d.width.as_ref().unwrap().number().unwrap().to_bits(),(-0.0f64).to_bits());
        assert_eq!(typed.representations[0].url, None);
        assert_eq!(typed.representations[1].url.as_deref(), Some("/mesh/🧊️capsule_J.glb"));
        let encoded=semio_framework_pack_json::to_json_string(&typed);
        assert_eq!(semio_framework_pack_json::parse(&encoded,semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap(),fixture["wire"]);
        let mut bad=fixture["wire"].clone();
        bad.get_mut("partKind").unwrap().as_object_mut().unwrap().remove("icon");
        assert!(semio_framework_pack_json::from_json_str::<GeometryWire>(&bad.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).is_err());
    }
}
