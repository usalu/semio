//! 🧩️ Puzzle catalog physical projection.
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use semio_framework_pack_json::{array,Value};
/// 🌉️ Maps this `PartKind` definition into the `s/plugin/puzzle` 5d catalog shape
/// (`Puzzle5dKindCatalogs`: `parts`/`grips`/`fasteners`/`ropes`), the seam puzzle imports through its
/// `Kit×Type` media port. Block owns no fastener/rope-kind rows, so those arrays stay empty here.
pub fn puzzle5d_catalog_fragment(definition: &Block5dSnapshot) -> Value {
    let vec3 = |v: [f64; 3]| array(v.iter().map(|c| Value::from(*c)));
    let grips: Vec<Value> = definition
        .grips
        .iter()
        .map(|grip| {
            semio_framework_pack_json::json!({
                "gripKind": grip.grip_kind.as_str(),
                "2d": { "angle": grip.angle, "gripKind": grip.grip_kind.as_str(), "radius": grip.radius_2d },
                "3d": { "position": vec3(grip.position), "direction": vec3(grip.direction), "radius": grip.radius_3d },
            })
        })
        .collect();
    let mesh_url = definition.representations.first().and_then(|representation| representation.mesh_url.clone());
    let part = semio_framework_pack_json::json!({
        "id": definition.part_kind.id.as_str(),
        "name": definition.part_kind.name.as_str(),
        "label": definition.part_kind.label.as_str(),
        "meshUrl": mesh_url,
        "grips": grips,
    });
    let grip_kinds: Vec<Value> = definition.grip_kinds.iter().map(|kind| semio_framework_pack_json::json!({ "id": kind.id.as_str(), "name": kind.name.as_str(), "label": kind.label.as_str(), "color": kind.color.as_str(), "defaultRopeKind": kind.default_rope_kind.as_str() })).collect();
    semio_framework_pack_json::json!({
        "schema": "manifest",
        "parts": [part],
        "grips": grip_kinds,
        "fasteners": Vec::<Value>::new(),
        "ropes": Vec::<Value>::new(),
        "kindCompatibility": definition.compatibility.iter().map(|rule| semio_framework_pack_json::json!({ "source": rule.source.as_str(), "target": rule.target.as_str(), "bidirectional": rule.bidirectional })).collect::<Vec<Value>>(),
    })
}


#[path = "../../../../../../../../../../../🔨️modules/🔀️exchange/🖐️5d/🧬️schema/🦀️.rs"]
mod catalog_geometry;

fn optional_word(value: Option<f64>) -> Result<Value, &'static str> {
    match value { Some(value) => catalog_geometry::binary64_word(value), None => Ok(Value::Null) }
}

fn words<const N: usize>(values: [f64; N]) -> Result<Value, &'static str> {
    values.into_iter().map(catalog_geometry::binary64_word).collect::<Result<Vec<_>, _>>().map(Value::Array)
}

fn optional_words<const N: usize>(values: Option<[f64; N]>) -> Result<Value, &'static str> {
    match values { Some(values) => words(values), None => Ok(Value::Null) }
}

fn escaped_contents(value: &str) -> Result<usize, &'static str> {
    if value.len() > catalog_geometry::MAX_TEXT_BYTES { return Err("string-budget-exceeded"); }
    escaped_byte_count(value)
}

fn escaped_byte_count(value: &str) -> Result<usize, &'static str> {
    value.chars().try_fold(0usize, |total, c| {
        let length = match c { '"' | '\\' | '\u{0008}' | '\u{000c}' | '\n' | '\r' | '\t' => 2, c if (c as u32) < 0x20 => 6, c => c.len_utf8() };
        total.checked_add(length).ok_or("encoded-budget-exceeded")
    })
}

fn budget_add(total: &mut usize, amount: usize) -> Result<(), &'static str> {
    *total = total.checked_add(amount).ok_or("encoded-budget-exceeded")?;
    Ok(())
}

fn budget_optional_text(total: &mut usize, value: Option<&str>) -> Result<(), &'static str> {
    if let Some(value) = value {
        *total = total.checked_sub(2).ok_or("encoded-budget-exceeded")?;
        budget_add(total, escaped_contents(value)?)?;
    }
    Ok(())
}

fn budget_optional_word(total: &mut usize, present: bool) -> Result<(), &'static str> {
    if present { budget_add(total, 23)?; }
    Ok(())
}

fn budget_optional_words(total: &mut usize, length: Option<usize>) -> Result<(), &'static str> {
    if let Some(length) = length {
        let encoded = length.checked_mul(28).and_then(|n| n.checked_add(1)).ok_or("encoded-budget-exceeded")?;
        *total = total.checked_sub(4).and_then(|n| n.checked_add(encoded)).ok_or("encoded-budget-exceeded")?;
    }
    Ok(())
}

/// 🌉️ Projects the bounded exact geometry profile without publishing it through a media port.
pub fn puzzle5d_geometry_fragment(definition: &Block5dSnapshot) -> Result<Value, &'static str> {
    if definition.schema != "block.5d" { return Err("foreign-source-schema"); }
    if !definition.compatibility.is_empty() { return Err("compatibility-identity-unsupported"); }
    if definition.part_kind.variant.is_some() { return Err("source-variant-unsupported"); }
    if !definition.attributes.is_empty() || !definition.authors.is_empty() { return Err("attribution-unsupported"); }
    let view2 = &definition.camera2d;
    let view3 = &definition.camera3d;
    if view2.x.to_bits() != 0 || view2.y.to_bits() != 0 || view2.zoom.to_bits() != 1.0f64.to_bits()
        || view3.position.iter().chain(view3.target.iter()).any(|coordinate| coordinate.to_bits() != 0)
        || view3.zoom.to_bits() != 1.0f64.to_bits() || definition.meta != Default::default() { return Err("source-view-unsupported"); }
    if definition.grip_kinds.len() > catalog_geometry::MAX_ROWS || definition.grips.len() > catalog_geometry::MAX_ROWS { return Err("row-budget-exceeded"); }
    let part = &definition.part_kind;
    let planar = &definition.part_2d;
    let spatial = &definition.part_3d;
    let mut demand = 302usize + r#","representations":[]"#.len();
    for value in [part.id.as_str(), part.name.as_str(), part.label.as_str(), part.description.as_str()] { budget_add(&mut demand, escaped_contents(value)?)?; }
    for value in [part.icon.as_deref(), part.unit.as_deref(), planar.shape.as_deref(), planar.color.as_deref(), planar.icon_kind.as_deref()] { budget_optional_text(&mut demand, value)?; }
    for value in [planar.radius, planar.width, planar.height] { budget_optional_word(&mut demand, value.is_some())?; }
    budget_optional_words(&mut demand, spatial.orientation.map(|_| 4))?;
    budget_optional_words(&mut demand, spatial.scale.map(|_| 3))?;
    for (index, kind) in definition.grip_kinds.iter().enumerate() {
        budget_add(&mut demand, 62 + if index != 0 { 1 } else { 0 })?;
        for value in [&kind.id, &kind.name, &kind.label, &kind.color, &kind.default_rope_kind] { budget_add(&mut demand, escaped_contents(value)?)?; }
    }
    for (index, grip) in definition.grips.iter().enumerate() {
        budget_add(&mut demand, 332 + if index != 0 { 1 } else { 0 })?;
        budget_add(&mut demand, escaped_contents(&grip.id)?)?;
        budget_add(&mut demand, escaped_contents(&grip.grip_kind)?)?;
    }
    let source_rows = &definition.representations;
    if source_rows.len() > catalog_geometry::MAX_REPRESENTATION_ITEMS { return Err("representation-budget-exceeded"); }
    for (index, row) in source_rows.iter().enumerate() {
        if !row.attributes.is_empty() { return Err("representation-attribution-unsupported"); }
        if row.tags.len() > catalog_geometry::MAX_REPRESENTATION_ITEMS { return Err("representation-budget-exceeded"); }
        budget_add(&mut demand, r#"{"id":"","name":"","url":null,"tags":[],"lod":null,"description":""}"#.len() + usize::from(index != 0))?;
        for value in [&row.id, &row.name, &row.description] { budget_add(&mut demand, escaped_contents(value)?)?; }
        budget_optional_text(&mut demand, row.lod.as_deref())?;
        if let Some(url) = row.mesh_url.as_deref() {
            catalog_geometry::representation_url(url)?;
            demand = demand.checked_sub(2).ok_or("encoded-budget-exceeded")?;
            budget_add(&mut demand, escaped_byte_count(url)?)?;
        }
        for (index, tag) in row.tags.iter().enumerate() {
            budget_add(&mut demand, 2 + usize::from(index != 0) + escaped_contents(tag)?)?;
        }
    }
    if demand > catalog_geometry::MAX_BYTES { return Err("encoded-budget-exceeded"); }
    let representations = source_rows.iter().map(|row| semio_framework_pack_json::json!({
        "id": row.id.as_str(), "name": row.name.as_str(), "url": row.mesh_url.as_deref(),
        "tags": array(row.tags.iter().map(|tag| Value::from(tag.as_str()))),
        "lod": row.lod.as_deref(), "description": row.description.as_str(),
    })).collect::<Vec<Value>>();
    let mut grips = Vec::with_capacity(definition.grips.len());
    for grip in &definition.grips {
        grips.push(semio_framework_pack_json::json!({"id": grip.id.as_str(), "gripKind": grip.grip_kind.as_str(), "angle": catalog_geometry::binary64_word(grip.angle)?, "radius2d": catalog_geometry::binary64_word(grip.radius_2d)?, "position": words(grip.position)?, "direction": words(grip.direction)?, "radius3d": catalog_geometry::binary64_word(grip.radius_3d)?}));
    }
    let kinds: Vec<Value> = definition.grip_kinds.iter().map(|kind| semio_framework_pack_json::json!({"id": kind.id.as_str(), "name": kind.name.as_str(), "label": kind.label.as_str(), "color": kind.color.as_str(), "defaultRopeKind": kind.default_rope_kind.as_str()})).collect();
    let value = semio_framework_pack_json::json!({
        "schema": catalog_geometry::SCHEMA,
        "partKind": {"id": part.id.as_str(), "name": part.name.as_str(), "label": part.label.as_str(), "description": part.description.as_str(), "icon": part.icon.as_deref(), "unit": part.unit.as_deref()},
        "presentation2d": {"shape": planar.shape.as_deref(), "radius": optional_word(planar.radius)?, "width": optional_word(planar.width)?, "height": optional_word(planar.height)?, "color": planar.color.as_deref(), "iconKind": planar.icon_kind.as_deref()},
        "presentation3d": {"orientation": optional_words(spatial.orientation)?, "scale": optional_words(spatial.scale)?},
        "grips": grips, "gripKinds": kinds, "representations": representations
    });
    if catalog_geometry::encoded_len(&value)? != demand { return Err("encoded-size-invariant"); }
    Ok(value)
}

#[cfg(test)]
mod geometry_tests {
    use super::*;

    #[test]
    fn golden_producer_refuses_loss_and_preserves_binary64() {
        let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../../../../../../🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let snapshot: Block5dSnapshot = semio_framework_pack_json::from_json_str(&fixture["source"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let wire = puzzle5d_geometry_fragment(&snapshot).unwrap();
        assert_eq!(wire, fixture["wire"]);
        assert_eq!(catalog_geometry::decode(&catalog_geometry::encode(&wire).unwrap()).unwrap(), wire);
        let mut escaped = snapshot.clone();
        escaped.part_kind.name = "é\n\t\"\\".into();
        escaped.part_kind.icon = Some("🌱".into());
        escaped.part_2d.width = None;
        assert!(puzzle5d_geometry_fragment(&escaped).is_ok());
        let mut bad = snapshot.clone();
        bad.camera2d.x = -0.0;
        assert_eq!(puzzle5d_geometry_fragment(&bad), Err("source-view-unsupported"));
        let mut bad = snapshot.clone();
        bad.part_kind.variant = Some("variant".into());
        assert_eq!(puzzle5d_geometry_fragment(&bad), Err("source-variant-unsupported"));
        let mut bad = snapshot.clone();
        bad.grips[0].grip_kind = "missing".into();
        assert_eq!(puzzle5d_geometry_fragment(&bad), Err("unresolved-grip-kind"));
        let mut repeated = snapshot.clone();
        repeated.representations[1].id = repeated.representations[0].id.clone();
        assert_eq!(puzzle5d_geometry_fragment(&repeated), Err("duplicate-representation-id"));
        let mut oversized = snapshot.clone();
        oversized.representations[1].mesh_url = Some("x".repeat(catalog_geometry::MAX_BYTES));
        assert_eq!(puzzle5d_geometry_fragment(&oversized), Err("encoded-budget-exceeded"));
        let mut bad = snapshot;
        bad.grips[0].angle = f64::INFINITY;
        assert_eq!(puzzle5d_geometry_fragment(&bad), Err("nonfinite-binary64"));
    }
}
