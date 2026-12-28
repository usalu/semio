//! 🧬️ Unpublished preparation of a bounded exact Block 5D geometry catalog.

use crate::standards::v1::subsets::any::schema::document_records::{Puzzle5dCatalogGripKind, Puzzle5dCatalogPartKind, Puzzle5dGripTemplate, Puzzle5dKindCatalogs, Puzzle5dKindPresentation2d, Puzzle5dKindPresentation3d, Puzzle5dRepresentation};
use semio_framework_pack_json::Value;
#[path = "🛬️native/🦀️.rs"]
pub mod native;
#[path = "🛬️owner/🦀️.rs"]
pub mod owner;
#[path = "../../../../../../../../../../../🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧬️schema/🦀️.rs"]
mod codec;

fn text(value: &Value) -> Result<&str, &'static str> { value.as_str().ok_or("invalid-text") }
fn optional_text(value: &Value) -> Result<Option<String>, &'static str> {
    if value.is_null() { Ok(None) } else { Ok(Some(text(value)?.to_owned())) }
}
fn optional_number(value: &Value) -> Result<Option<f64>, &'static str> {
    if value.is_null() { Ok(None) } else { Ok(Some(codec::binary64(value)?)) }
}
fn vector<const N: usize>(value: &Value) -> Result<[f64; N], &'static str> {
    let input = value.as_array().ok_or("invalid-vector")?;
    if input.len() != N { return Err("invalid-vector"); }
    let mut output = [0.0; N];
    for (out, value) in output.iter_mut().zip(input) { *out = codec::binary64(value)?; }
    Ok(output)
}
fn optional_vector<const N: usize>(value: &Value) -> Result<Option<[f64; N]>, &'static str> {
    if value.is_null() { Ok(None) } else { Ok(Some(vector(value)?)) }
}

/// 📥️ Builds owned candidate rows only; no document or media port is mutated or published.
pub fn prepare_block5d_geometry_catalog(input: &str) -> Result<Puzzle5dKindCatalogs, &'static str> {
    let value = codec::decode(input)?;
    let part = &value["partKind"];
    let planar = &value["presentation2d"];
    let spatial = &value["presentation3d"];
    let mut grips = Vec::with_capacity(value["grips"].as_array().ok_or("invalid-grips")?.len());
    for row in value["grips"].as_array().ok_or("invalid-grips")? {
        grips.push(Puzzle5dGripTemplate {
            id: text(&row["id"])?.to_owned(),
            grip_kind: Some(text(&row["gripKind"])?.to_owned()),
            angle_2d: Some(codec::binary64(&row["angle"])?),
            radius_2d: Some(codec::binary64(&row["radius2d"])?),
            point: vector(&row["position"])?,
            direction: vector(&row["direction"])?,
            radius: Some(codec::binary64(&row["radius3d"])?),
            ..Default::default()
        });
    }
    let mut grip_kinds = Vec::with_capacity(value["gripKinds"].as_array().ok_or("invalid-grip-kinds")?.len());
    for row in value["gripKinds"].as_array().ok_or("invalid-grip-kinds")? {
        grip_kinds.push(Puzzle5dCatalogGripKind {
            id: text(&row["id"])?.to_owned(),
            name: text(&row["name"])?.to_owned(),
            label: Some(text(&row["label"])?.to_owned()),
            color: text(&row["color"])?.to_owned(),
            default_rope_kind: text(&row["defaultRopeKind"])?.to_owned(),
            ..Default::default()
        });
    }
    let mut representations = Vec::new();
    for row in value["representations"].as_array().ok_or("invalid-representations")? {
        representations.push(Puzzle5dRepresentation {
            id: text(&row["id"])?.to_owned(),
            name: text(&row["name"])?.to_owned(),
            url: optional_text(&row["url"])?.unwrap_or_default(),
            tags: row["tags"].as_array().ok_or("invalid-representation-tags")?.iter()
                .map(|tag| text(tag).map(str::to_owned)).collect::<Result<Vec<_>, _>>()?,
            lod: optional_text(&row["lod"])?,
            description: text(&row["description"])?.to_owned(),
            ..Default::default()
        });
    }
    let part = Puzzle5dCatalogPartKind {
        id: text(&part["id"])?.to_owned(),
        name: text(&part["name"])?.to_owned(),
        label: text(&part["label"])?.to_owned(),
        description: text(&part["description"])?.to_owned(),
        icon: optional_text(&part["icon"])?.unwrap_or_default(),
        unit: optional_text(&part["unit"])?.unwrap_or_default(),
        presentation_2d: Some(Puzzle5dKindPresentation2d {
            shape: optional_text(&planar["shape"])?,
            radius: optional_number(&planar["radius"])?,
            width: optional_number(&planar["width"])?,
            height: optional_number(&planar["height"])?,
            color: optional_text(&planar["color"])?,
            icon_kind: optional_text(&planar["iconKind"])?,
        }),
        presentation_3d: Some(Puzzle5dKindPresentation3d {
            orientation: optional_vector(&spatial["orientation"])?,
            scale: optional_vector(&spatial["scale"])?,
        }),
        grips,
        representations,
        ..Default::default()
    };
    Ok(Puzzle5dKindCatalogs { parts: vec![part], grips: grip_kinds, ..Default::default() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn golden_receiver_preserves_authored_geometry_and_refuses_bad_input() {
        let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../../../../../../🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let wire = fixture["wire"].to_string();
        let catalog = prepare_block5d_geometry_catalog(&wire).unwrap();
        let part = &catalog.parts[0];
        assert_eq!(part.id, "part-a");
        assert_eq!(part.representations.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), ["reference", "capsule-shell"]);
        assert!(part.representations[0].url.is_empty());
        assert_eq!(part.representations[1].url, "/mesh/🧊️capsule_J.glb");
        assert_eq!(part.representations[1].tags, ["detail", "müller"]);

        assert_eq!(part.presentation_2d.as_ref().unwrap().width.unwrap().to_bits(), (-0.0f64).to_bits());
        assert_eq!(part.presentation_3d.as_ref().unwrap().scale, Some([2.0, 3.0, 4.0]));
        assert_eq!(part.grips[0].id, "g-asym");
        assert_eq!(part.grips[0].angle_2d, Some(0.3));
        assert_eq!(part.grips[0].radius_2d, Some(11.0));
        assert_eq!(part.grips[0].radius, Some(0.75));
        assert_eq!(catalog.grips[0].name, "Socket");
        assert_eq!(catalog.grips[0].label.as_deref(), Some("Socket A"));
        use crate::standards::v1::subsets::any::schema::mutations::{apply_puzzle5d_mutation, replace_kind_catalogs, Puzzle5dMutation};
        use semio_s_artifact_puzzle_5d_kind_catalogs::standards::v1::subsets::any::schema::kind_catalogs::kind_catalogs_of;
        use pack::snapshot::ArtifactPack;
        let base = crate::Puzzle5dSnapshot::default();
        let event: Puzzle5dMutation = replace_kind_catalogs(Some(catalog.clone()));
        let inverse = <Puzzle5dMutation as protocol::ColdMutation<crate::Puzzle5dSnapshot>>::inverse(&event, &base).unwrap();
        let mut changed = base.clone();
        apply_puzzle5d_mutation(&mut changed, &event).unwrap();
        let reopened = crate::Puzzle5dSnapshot::decode_pack(&changed.encode_pack()).unwrap();
        let restored = kind_catalogs_of(&reopened.kind_catalogs, &reopened.kind_catalogs_extra).unwrap();
        assert_eq!(restored, catalog);
        assert_eq!(restored.parts[0].presentation_2d.as_ref().unwrap().width.unwrap().to_bits(), (-0.0f64).to_bits());
        for event in inverse.iter().rev() { apply_puzzle5d_mutation(&mut changed, event).unwrap(); }
        assert_eq!(changed, base);
        let mut bad = fixture["wire"].clone();
        bad.get_mut("grips").unwrap().as_array_mut().unwrap()[0].as_object_mut().unwrap().insert("gripKind", Value::from("missing"));
        assert_eq!(prepare_block5d_geometry_catalog(&bad.to_string()), Err("unresolved-grip-kind"));
    }
}
