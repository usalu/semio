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
    let mesh_url = definition.representations.iter()
        .find_map(|representation| representation.mesh_url.as_deref().filter(|url| !url.is_empty()));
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
#[path = "../../../../../../../../../../../🔨️modules/🔀️exchange/🎒️catalog-bundles/🦀️.rs"]
mod catalog_bundle;

#[path = "../../../../../../../../../../../🔨️modules/🔀️exchange/🎒️catalog-plan/🦀️.rs"]
mod catalog_plan;
use std::collections::BTreeMap;

/// 🏷️ Exact structured media schema sent to the Puzzle kit input.
pub const PUZZLE5D_GEOMETRY_SCHEMA: &str = catalog_geometry::SCHEMA;
/// 🎒️ Intrinsic ZIP bytes for a live catalog whose meshes exceed the inline JSON profile.
pub const PUZZLE5D_BUNDLE_SCHEMA: &str = catalog_bundle::BLOCK5D_SCHEMA;

/// 🧾️ Serializes the catalog summary when all authored URLs can travel independently.
pub fn puzzle5d_catalog_summary_json(definition: &Block5dSnapshot) -> Result<String, &'static str> {
    for url in definition.representations.iter().filter_map(|row| row.mesh_url.as_deref()) {
        catalog_bundle::validate_unattached_url(url)?;
    }
    Ok(puzzle5d_catalog_fragment(definition).to_string())
}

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

fn budget_attribute(total: &mut usize, index: usize, key: &str, value: &str, definition: Option<&str>) -> Result<(), &'static str> {
    budget_add(total, r#"{"key":"","value":"","definition":null}"#.len() + usize::from(index != 0))?;
    budget_add(total, escaped_contents(key)?)?;
    budget_add(total, escaped_contents(value)?)?;
    budget_optional_text(total, definition)
}

fn attribute_json(key: &str, value: &str, definition: Option<&str>) -> Value {
    semio_framework_pack_json::json!({"key": key, "value": value, "definition": definition})
}

/// 🌉️ Projects the bounded exact geometry profile without publishing it through a media port.
pub fn puzzle5d_geometry_fragment(definition: &Block5dSnapshot) -> Result<Value, &'static str> {
    geometry_value_and_extent(definition, &BTreeMap::new()).map(|(value, _)| value)
}

fn geometry_value_and_extent(definition: &Block5dSnapshot, aliases: &BTreeMap<usize, String>) -> Result<(Value, usize), &'static str> {
    if definition.schema != "block.5d" { return Err("foreign-source-schema"); }
    if definition.compatibility.len() > catalog_geometry::MAX_ROWS { return Err("compatibility-budget-exceeded"); }
    if definition.attributes.len() > catalog_geometry::MAX_ROWS || definition.authors.len() > catalog_geometry::MAX_ROWS { return Err("attribution-budget-exceeded"); }
    let source_context = definition.source_preview();
    if definition.grip_kinds.len() > catalog_geometry::MAX_ROWS || definition.grips.len() > catalog_geometry::MAX_ROWS { return Err("row-budget-exceeded"); }
    let part = &definition.part_kind;
    let planar = &definition.part_2d;
    let spatial = &definition.part_3d;
    let mut demand = 302usize + r#","representations":[],"blockSource":null,"attributes":[],"authors":[]"#.len();
    if let Some((camera2d, camera3d)) = source_context {
        budget_add(&mut demand, r#"{"camera2d":null,"camera3d":null,"description":"","variant":null,"compatibility":[]}"#.len() - "null".len())?;
        budget_optional_words(&mut demand, Some(camera2d.len()))?;
        budget_optional_words(&mut demand, Some(camera3d.len()))?;
        budget_add(&mut demand, escaped_contents(&definition.meta.description)?)?;
        budget_optional_text(&mut demand, part.variant.as_deref())?;
        for (index, rule) in definition.compatibility.iter().enumerate() {
            budget_add(&mut demand, r#"{"id":"","source":"","target":"","bidirectional":true}"#.len()
                + usize::from(index != 0) + usize::from(!rule.bidirectional))?;
            for value in [&rule.id, &rule.source, &rule.target] { budget_add(&mut demand, escaped_contents(value)?)?; }
        }
    }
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
    for (index, row) in definition.attributes.iter().enumerate() {
        budget_attribute(&mut demand, index, &row.key, &row.value, row.definition.as_deref())?;
    }
    for (index, row) in definition.authors.iter().enumerate() {
        budget_add(&mut demand, r#"{"id":"","name":"","email":null}"#.len() + usize::from(index != 0))?;
        budget_add(&mut demand, escaped_contents(&row.id)?)?;
        budget_add(&mut demand, escaped_contents(&row.name)?)?;
        budget_optional_text(&mut demand, row.email.as_deref())?;
    }
    let source_rows = &definition.representations;
    if source_rows.len() > catalog_geometry::MAX_REPRESENTATION_ITEMS { return Err("representation-budget-exceeded"); }
    for (index, row) in source_rows.iter().enumerate() {
        if row.attributes.len() > catalog_geometry::MAX_ROWS { return Err("attribution-budget-exceeded"); }
        for (index, attribute) in row.attributes.iter().enumerate() {
            budget_attribute(&mut demand, index, &attribute.key, &attribute.value, attribute.definition.as_deref())?;
        }
        if row.tags.len() > catalog_geometry::MAX_REPRESENTATION_ITEMS { return Err("representation-budget-exceeded"); }
        budget_add(&mut demand, r#"{"id":"","name":"","url":null,"tags":[],"lod":null,"description":"","attributes":[]}"#.len() + usize::from(index != 0))?;
        for value in [&row.id, &row.name, &row.description] { budget_add(&mut demand, escaped_contents(value)?)?; }
        budget_optional_text(&mut demand, row.lod.as_deref())?;
        if let Some(url) = aliases.get(&index).map(String::as_str).or(row.mesh_url.as_deref()) {
            catalog_geometry::representation_url(url)?;
            if !aliases.contains_key(&index) {
                catalog_bundle::validate_unattached_url(url)?;
            }
            demand = demand.checked_sub(2).ok_or("encoded-budget-exceeded")?;
            budget_add(&mut demand, escaped_byte_count(url)?)?;
        }
        for (index, tag) in row.tags.iter().enumerate() {
            budget_add(&mut demand, 2 + usize::from(index != 0) + escaped_contents(tag)?)?;
        }
    }
    if demand > catalog_geometry::MAX_BYTES { return Err("encoded-budget-exceeded"); }
    let representations = source_rows.iter().enumerate().map(|(index, row)| semio_framework_pack_json::json!({
        "id": row.id.as_str(), "name": row.name.as_str(), "url": aliases.get(&index).map(String::as_str).or(row.mesh_url.as_deref()),
        "tags": array(row.tags.iter().map(|tag| Value::from(tag.as_str()))),
        "lod": row.lod.as_deref(), "description": row.description.as_str(),
        "attributes": row.attributes.iter().map(|attribute| attribute_json(&attribute.key, &attribute.value, attribute.definition.as_deref())).collect::<Vec<_>>(),
    })).collect::<Vec<Value>>();
    let mut grips = Vec::with_capacity(definition.grips.len());
    for grip in &definition.grips {
        grips.push(semio_framework_pack_json::json!({"id": grip.id.as_str(), "gripKind": grip.grip_kind.as_str(), "angle": catalog_geometry::binary64_word(grip.angle)?, "radius2d": catalog_geometry::binary64_word(grip.radius_2d)?, "position": words(grip.position)?, "direction": words(grip.direction)?, "radius3d": catalog_geometry::binary64_word(grip.radius_3d)?}));
    }
    let kinds: Vec<Value> = definition.grip_kinds.iter().map(|kind| semio_framework_pack_json::json!({"id": kind.id.as_str(), "name": kind.name.as_str(), "label": kind.label.as_str(), "color": kind.color.as_str(), "defaultRopeKind": kind.default_rope_kind.as_str()})).collect();
    let attributes = definition.attributes.iter().map(|row| attribute_json(&row.key, &row.value, row.definition.as_deref())).collect::<Vec<_>>();
    let authors = definition.authors.iter().map(|row| semio_framework_pack_json::json!({
        "id": row.id.as_str(), "name": row.name.as_str(), "email": row.email.as_deref(),
    })).collect::<Vec<Value>>();
    let mut value = semio_framework_pack_json::json!({
        "schema": catalog_geometry::SCHEMA,
        "partKind": {"id": part.id.as_str(), "name": part.name.as_str(), "label": part.label.as_str(), "description": part.description.as_str(), "icon": part.icon.as_deref(), "unit": part.unit.as_deref()},
        "presentation2d": {"shape": planar.shape.as_deref(), "radius": optional_word(planar.radius)?, "width": optional_word(planar.width)?, "height": optional_word(planar.height)?, "color": planar.color.as_deref(), "iconKind": planar.icon_kind.as_deref()},
        "presentation3d": {"orientation": optional_words(spatial.orientation)?, "scale": optional_words(spatial.scale)?},
        "grips": grips, "gripKinds": kinds, "representations": representations, "blockSource": null, "attributes": attributes, "authors": authors
    });
    if let Some((camera2d, camera3d)) = source_context {
        value.as_object_mut().expect("catalog is an object").insert("blockSource", semio_framework_pack_json::json!({
            "camera2d": words(camera2d)?,
            "camera3d": words(camera3d)?,
            "description": definition.meta.description.as_str(),
            "variant": part.variant.as_deref(),
            "compatibility": definition.compatibility.iter().map(|rule| semio_framework_pack_json::json!({
                "id": rule.id.as_str(), "source": rule.source.as_str(), "target": rule.target.as_str(), "bidirectional": rule.bidirectional,
            })).collect::<Vec<_>>(),
        }));
    }
    if catalog_geometry::encoded_len(&value)? != demand { return Err("encoded-size-invariant"); }
    Ok((value, demand))
}

/// 📄️ Encodes the shared exact Puzzle geometry profile as bounded UTF-8 JSON.
pub fn puzzle5d_geometry_json(definition: &Block5dSnapshot) -> Result<String, &'static str> {
    let (value, demand) = geometry_value_and_extent(definition, &BTreeMap::new())?;
    let output = value.to_string();
    if output.len() != demand { return Err("encoded-size-invariant"); }
    Ok(output)
}

/// 🎒️ Plans a host-resolved portable ZIP without reading stored mesh bytes.
pub fn puzzle5d_geometry_plan(definition: &Block5dSnapshot, revision: [u8; 32]) -> Result<Value, &'static str> {
    let assets = catalog_plan::collect(definition.representations.iter().map(|row| row.mesh_url.as_deref()))?;
    let aliases = assets.rows.iter().map(|row| (row.ordinal, catalog_bundle::reference(row.ordinal))).collect();
    let (value, demand) = geometry_value_and_extent(definition, &aliases)?;
    let catalog = value.to_string();
    if catalog.len() != demand { return Err("encoded-size-invariant"); }
    catalog_plan::finish(catalog, catalog_geometry::MAX_BYTES, assets, revision)
}

/// 🎒️ Exports native GLB bytes as portable members while the metadata stays within the catalog wire budget.
pub fn puzzle5d_geometry_bundle(definition: &Block5dSnapshot) -> Result<Vec<u8>, &'static str> {
    puzzle5d_geometry_bundle_with(definition, |_, _| Err("unavailable-catalog-byte-file"))
}

/// 🔓️ Reads only authored representation URLs from the explicitly authorized byte source.
pub fn puzzle5d_geometry_bundle_with(
    definition: &Block5dSnapshot,
    read: impl FnMut(&str, usize) -> Result<Vec<u8>, &'static str>,
) -> Result<Vec<u8>, &'static str> {
    let meshes = catalog_bundle::resolved_meshes(definition.representations.iter().map(|row| row.mesh_url.as_deref()), read)?;
    if meshes.is_empty() { return Err("encoded-budget-exceeded"); }
    let aliases = meshes.keys().map(|&index| (index, catalog_bundle::reference(index))).collect();
    let (value, demand) = geometry_value_and_extent(definition, &aliases)?;
    let catalog = value.to_string();
    if catalog.len() != demand { return Err("encoded-size-invariant"); }
    catalog_bundle::CatalogBundle { catalog, meshes }.encode(catalog_geometry::MAX_BYTES)
}

#[cfg(test)]
mod geometry_tests {
    use super::*;

    #[test]
    fn block5d_geometry_export_bundles_original_glbs_at_authored_ordinals() {
        use semio_framework_pack_json::{JsonMemberPolicy, from_json_str, parse};
        let fixture = parse(include_str!("../../../../../../../../../../../🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json"), JsonMemberPolicy::Reject).unwrap();
        let mut block: Block5dSnapshot = from_json_str(&fixture["source"].to_string(), JsonMemberPolicy::Reject).unwrap();
        let mesh_url = |source: &[u8]| format!("{}{}", catalog_bundle::GLB_DATA_PREFIX, semio_framework_io_base64::base64_standard_encode(source));
        let source = catalog_bundle::fixture_mesh();
        block.representations[1].mesh_url = Some(mesh_url(&source));
        let mut bytes_by_ordinal = BTreeMap::from([(1, source)]);
        let mut expected = fixture["wire"].clone();
        let mut rows = expected["representations"].as_array().unwrap().to_vec();
        rows[1].as_object_mut().unwrap().insert("url", Value::from(catalog_bundle::reference(1)));
        for row in fixture["bundle"]["additionalRepresentations"].as_array().unwrap() {
            let index = block.representations.len();
            block.representations.push(from_json_str(&row["source"].to_string(), JsonMemberPolicy::Reject).unwrap());
            if !row["attachment"].is_null() {
                assert_eq!(row["attachment"]["index"].as_u64(), Some(index as u64));
                let source = catalog_bundle::fixture_triangle(&row["mesh"]);
                block.representations[index].mesh_url = Some(mesh_url(&source));
                bytes_by_ordinal.insert(index, source);
            }
            rows.push(row["wire"].clone());
        }
        expected.as_object_mut().unwrap().insert("representations", array(rows));
        assert_eq!(puzzle5d_geometry_json(&block).unwrap_err(), "encoded-budget-exceeded");
        let archive = puzzle5d_geometry_bundle(&block).unwrap();
        let decoded = catalog_bundle::CatalogBundle::decode(&archive, catalog_geometry::MAX_BYTES).unwrap();
        assert_eq!(decoded.meshes, bytes_by_ordinal.iter().map(|(&index, bytes)| (index, bytes.as_slice())).collect::<BTreeMap<_, _>>());
        assert_eq!(catalog_geometry::decode(decoded.catalog).unwrap(), expected);
        let retained = &bytes_by_ordinal[&1];
        let stored = format!("semio-blob:{}:{}b", "a".repeat(64), retained.len());
        block.representations[1].mesh_url = Some(stored.clone());
        block.representations[1].mesh_url = Some(format!("semio-blob:{}:{}b", "a".repeat(64), catalog_bundle::MAX_BYTES));
        let error = puzzle5d_geometry_plan(&block, [0xab; 32]).unwrap_err();
        let notice = semio_s_plugin_block_exchange::PUZZLE_CATALOG_ARCHIVE_LIMIT_NOTICE;
        assert_eq!(error, notice.0);
        assert_eq!(semio_s_plugin_block_exchange::puzzle_catalog_export_fault(error).code.as_str(), notice.0);
        block.representations[1].mesh_url = Some(stored.clone());
        let plan = puzzle5d_geometry_plan(&block, [0xab; 32]).unwrap();
        let entries = plan["entries"].as_array().unwrap();
        assert_eq!(plan["version"].as_u64(), Some(1));
        assert_eq!(plan["revision"].as_str(), Some("abababababababababababababababababababababababababababababababab"));
        assert_eq!(entries[0]["path"].as_str(), Some("catalog.json"));
        assert_eq!(entries[1]["path"].as_str(), Some("meshes/1.glb"));
        assert_eq!(entries[1]["reference"].as_str(), Some(stored.as_str()));
        let planned = catalog_geometry::decode(entries[0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(planned, expected);
        assert_eq!(puzzle5d_geometry_json(&block).unwrap_err(), "unavailable-catalog-byte-file");
        assert_eq!(puzzle5d_catalog_summary_json(&block).unwrap_err(), "unavailable-catalog-byte-file");
        assert_eq!(puzzle5d_geometry_bundle(&block).unwrap_err(), "unavailable-catalog-byte-file");
        let archive = puzzle5d_geometry_bundle_with(&block, |url, limit| {
            assert_eq!(url, stored);
            assert!(retained.len() <= limit);
            Ok(retained.clone())
        }).unwrap();
        let decoded = catalog_bundle::CatalogBundle::decode(&archive, catalog_geometry::MAX_BYTES).unwrap();
        assert_eq!(decoded.meshes[&1], retained.as_slice());
        assert_eq!(catalog_geometry::decode(decoded.catalog).unwrap(), expected);
    }

    #[test]
    fn golden_producer_refuses_loss_and_preserves_binary64() {
        let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../../../../../../🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let snapshot: Block5dSnapshot = semio_framework_pack_json::from_json_str(&fixture["source"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let wire = puzzle5d_geometry_fragment(&snapshot).unwrap();
        assert_eq!(wire, fixture["wire"]);
        let summary = puzzle5d_catalog_fragment(&snapshot);
        assert!(fixture["wire"]["representations"][0]["url"].is_null());
        assert_eq!(summary["parts"][0]["meshUrl"], fixture["wire"]["representations"][1]["url"]);
        assert_eq!(catalog_geometry::decode(&catalog_geometry::encode(&wire).unwrap()).unwrap(), wire);
        let mut escaped = snapshot.clone();
        escaped.part_kind.name = "é\n\t\"\\".into();
        escaped.part_kind.icon = Some("🌱".into());
        escaped.part_2d.width = None;
        assert!(puzzle5d_geometry_fragment(&escaped).is_ok());
        let mut bad = snapshot.clone();
        bad.camera2d.x = f64::INFINITY;
        assert_eq!(puzzle5d_geometry_fragment(&bad), Err("nonfinite-binary64"));
        let mut variant = snapshot.clone();
        variant.part_kind.variant = Some(String::new());
        let with_empty = puzzle5d_geometry_fragment(&variant).unwrap();
        assert_eq!(with_empty["blockSource"]["variant"].as_str(), Some(""));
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
