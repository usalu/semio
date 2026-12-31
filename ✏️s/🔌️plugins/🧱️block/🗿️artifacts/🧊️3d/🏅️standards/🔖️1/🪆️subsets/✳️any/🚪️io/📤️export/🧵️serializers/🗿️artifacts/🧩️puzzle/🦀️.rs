//! 🧩️ Puzzle3D catalog media projection.
use semio_framework_pack_json::{array, json, Value};
use semio_s_artifact_block_3d_model::{vortex_kinds_of, Block3dSnapshot};

#[path = "../../../../../../../../../../../🔨️modules/🔀️exchange/🎒️catalog-bundles/🦀️.rs"]
mod catalog_bundle;

#[path = "../../../../../../../../../../../🔨️modules/🔀️exchange/🎒️catalog-plan/🦀️.rs"]
mod catalog_plan;

/// 📏️ The maximum unencoded JSON file accepted by the Puzzle3D catalog picker.
pub const PUZZLE3D_CATALOG_FILE_BYTES: usize = catalog_bundle::PUZZLE3D_MANIFEST_BYTES;

/// 📦️ A standalone catalog is JSON when it fits, or a ZIP carrying exact GLB members.
pub enum Puzzle3dCatalogTransfer { Json(String), Zip(Vec<u8>) }

/// 🔀️ Selects the same bounded catalog transport for the named export and the live port.
pub fn puzzle3d_catalog_transfer(definition: &Block3dSnapshot) -> Result<Puzzle3dCatalogTransfer, &'static str> {
    puzzle3d_catalog_transfer_with(definition, |_, _| Err("unavailable-catalog-byte-file"))
}

/// 🗃️ Reads the authored representation URLs through a caller bound to the same snapshot.
pub fn puzzle3d_catalog_transfer_with(
    definition: &Block3dSnapshot,
    read: impl FnMut(&str, usize) -> Result<Vec<u8>, &'static str>,
) -> Result<Puzzle3dCatalogTransfer, &'static str> {
    if let Some(json) = puzzle3d_catalog_json(definition, PUZZLE3D_CATALOG_FILE_BYTES) {
        return Ok(Puzzle3dCatalogTransfer::Json(json));
    }
    let meshes = catalog_bundle::resolved_meshes(definition.representations.iter().map(|row| row.mesh_url.as_deref()), read)?;
    if meshes.is_empty() { return Err("encoded-budget-exceeded"); }
    let fragment = catalog_fragment(definition, |index| meshes.contains_key(&index));
    semio_framework_pack_json::bounded_json_len(&fragment, PUZZLE3D_CATALOG_FILE_BYTES).ok_or("encoded-budget-exceeded")?;
    let bundle = catalog_bundle::CatalogBundle { catalog: fragment.to_string(), meshes };
    bundle.encode(PUZZLE3D_CATALOG_FILE_BYTES).map(Puzzle3dCatalogTransfer::Zip)
}

/// 🎒️ Plans a host-resolved portable ZIP without reading stored mesh bytes.
pub fn puzzle3d_catalog_plan(definition: &Block3dSnapshot, revision: [u8; 32]) -> Result<Value, &'static str> {
    let assets = catalog_plan::collect(definition.representations.iter().map(|row| row.mesh_url.as_deref()))?;
    let fragment = catalog_fragment(definition, |index| assets.rows.iter().any(|row| row.ordinal == index));
    semio_framework_pack_json::bounded_json_len(&fragment, PUZZLE3D_CATALOG_FILE_BYTES).ok_or("encoded-budget-exceeded")?;
    catalog_plan::finish(fragment.to_string(), PUZZLE3D_CATALOG_FILE_BYTES, assets, revision)
}

/// 🧾️ Serializes a catalog only when the JSON body fits its declared transfer allowance.
pub fn puzzle3d_catalog_json(definition: &Block3dSnapshot, maximum_bytes: usize) -> Option<String> {
    definition.representations.iter().try_fold(maximum_bytes, |remaining, row| {
        if row.mesh_url.as_deref().is_some_and(|url| catalog_bundle::validate_unattached_url(url).is_err()) {
            return None;
        }
        remaining.checked_sub(row.mesh_url.as_ref().map_or(0, String::len))
    })?;
    let fragment = puzzle3d_catalog_fragment(definition);
    semio_framework_pack_json::bounded_json_len(&fragment, maximum_bytes)?;
    Some(fragment.to_string())
}

fn mesh_mime(url: &str) -> &str {
    if let Some((mime, _)) = url.strip_prefix("data:").and_then(|data| data.split_once([';', ','])) {
        return mime;
    }
    let path = url.split(['?', '#']).next().unwrap_or_default();
    match path.rsplit_once('.').map(|(_, extension)| extension) {
        Some(extension) if extension.eq_ignore_ascii_case("glb") => "model/gltf-binary",
        Some(extension) if extension.eq_ignore_ascii_case("gltf") => "model/gltf+json",
        _ => "",
    }
}

/// 🌉️ Projects the authored kind and its ordered representations into the Puzzle3D Kit catalog.
pub fn puzzle3d_catalog_fragment(definition: &Block3dSnapshot) -> Value {
    catalog_fragment(definition, |_| false)
}

fn catalog_fragment(definition: &Block3dSnapshot, attached: impl Fn(usize) -> bool) -> Value {
    let identity = &definition.object_kind;
    let vec3 = |v: [f64; 3]| array(v.into_iter().map(Value::from));
    let representations = definition.representations.iter().enumerate().map(|(index, row)| {
        let authored = row.mesh_url.as_deref().unwrap_or_default();
        let reference = attached(index).then(|| catalog_bundle::reference(index));
        let url = reference.as_deref().unwrap_or(authored);
        let mime = if reference.is_some() { "model/gltf-binary" } else { mesh_mime(authored) };
        let mut representation = json!({
            "id": row.id.as_str(), "name": row.name.as_str(), "url": url, "mime": mime,
            "tags": array(row.tags.iter().map(|tag| Value::from(tag.as_str()))),
            "lod": row.lod.as_deref(), "description": row.description.as_str(),
        });
        if !row.attributes.is_empty() {
            let attributes = array(row.attributes.iter().map(|attribute| json!({
                "key": attribute.key.as_str(), "value": attribute.value.as_str(), "definition": attribute.definition.as_deref(),
            })));
            representation.as_object_mut().expect("representation object").insert("attributes", attributes);
        }
        representation
    }).collect::<Vec<_>>();
    let vortices = definition.vortices.iter().map(|vortex| json!({
        "id": vortex.id.as_str(), "name": vortex.id.as_str(), "label": vortex.label.as_deref().unwrap_or_default(),
        "vortexKind": Some(vortex.vortex_kind.as_str()).filter(|kind| !kind.is_empty()),
        "point": vec3(vortex.position), "direction": vec3(vortex.direction), "radius": vortex.radius,
    })).collect::<Vec<_>>();
    let attributes = definition.attributes.iter().map(|row| json!({
        "key": row.key.as_str(), "value": row.value.as_str(), "definition": row.definition.as_deref(),
    })).collect::<Vec<_>>();
    let authors = definition.authors.iter().map(|row| json!({
        "id": row.id.as_str(), "name": row.name.as_str(), "email": row.email.as_deref().unwrap_or_default(),
    })).collect::<Vec<_>>();
    let mut object_kind = json!({
        "id": identity.id.as_str(), "name": identity.name.as_str(), "label": identity.label.as_str(),
        "description": identity.description.as_str(), "icon": identity.icon.as_deref().unwrap_or_default(),
        "unit": identity.unit.as_deref().unwrap_or_default(),
        "representations": representations, "vortices": vortices, "attributes": attributes, "authors": authors,
    });
    if let Some(variant) = &identity.variant {
        object_kind.as_object_mut().expect("object kind").insert("variant", Value::from(variant.as_str()));
    }
    let vortex_kinds = vortex_kinds_of(definition).iter().map(|kind| json!({
        "id": kind.id.as_str(), "name": kind.name.as_str(), "label": kind.label.as_str(), "color": kind.color.as_str(),
        "defaultCableKind": kind.default_cable_kind.as_str(),
    })).collect::<Vec<_>>();
    let kind_compatibility = definition.compatibility.iter().map(|rule| json!({
        "id": rule.id.as_str(), "source": rule.source.as_str(), "target": rule.target.as_str(), "bidirectional": rule.bidirectional,
    })).collect::<Vec<_>>();
    json!({
        "schema": "manifest",
        "objectKinds": [object_kind],
        "vortexKinds": vortex_kinds,
        "cableKinds": Vec::<Value>::new(),
        "attractionKinds": Vec::<Value>::new(),
        "kindCompatibility": kind_compatibility,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_pack_json::{parse, to_dsl_value, JsonMemberPolicy};
    use semio_framework_value::FromValue;

    fn fixture_section<T: FromValue>(source: &Value, key: &str) -> T {
        T::from_value(to_dsl_value(&source[key])).expect("valid Block3D source fixture")
    }

    #[test]
    fn puzzle3d_catalog_archives_the_original_large_glbs_by_ordinal() {
        let fixture = parse(include_str!("../../../../🧪️tests/🧫️fixtures/🗜️document-zip.json"), JsonMemberPolicy::Reject).unwrap();
        let law = &fixture["portableCatalog"];
        let mesh = catalog_bundle::fixture_triangle(&law["mesh"]);
        let asset = catalog_bundle::mesh_data_url(&mesh).unwrap();
        let external = law["portableUrl"].as_str().unwrap();
        let mut block = Block3dSnapshot::default();
        for (index, mesh_url) in [None, Some(asset.clone()), Some(external.into()), Some(asset)].into_iter().enumerate() {
            let name = format!("shape-{index}");
            let row = json!({"row":{"id":name.as_str(),"name":name.as_str(),"meshUrl":mesh_url.as_deref(),"tags":[],"description":"","attributes":[]}});
            block.representations.push(fixture_section(&row, "row"));
        }
        let Puzzle3dCatalogTransfer::Zip(bytes) = puzzle3d_catalog_transfer(&block).unwrap() else { panic!("large catalog must be a ZIP"); };
        let maximum = law["manifestLimit"].as_u64().unwrap() as usize;
        assert!(bytes.len() > maximum && bytes.len() <= law["archiveLimit"].as_u64().unwrap() as usize);
        let archive = catalog_bundle::CatalogBundle::decode(&bytes, maximum).unwrap();
        assert_eq!(archive.meshes.keys().copied().collect::<Vec<_>>(), vec![1, 3]);
        assert!(archive.meshes.values().all(|member| *member == mesh.as_slice()));
        let catalog = parse(archive.catalog, JsonMemberPolicy::Reject).unwrap();
        let rows = catalog["objectKinds"].as_array().unwrap()[0]["representations"].as_array().unwrap();
        assert_eq!(rows[0]["url"].as_str(), Some(""));
        assert_eq!(rows[1]["url"].as_str(), Some("semio-catalog:meshes/1.glb"));
        assert_eq!(rows[2]["url"].as_str(), Some(external));
        assert_eq!(rows[3]["url"].as_str(), Some("semio-catalog:meshes/3.glb"));
        let stored = format!("semio-blob:{}:{}b", "a".repeat(64), mesh.len());
        block.representations[1].mesh_url = Some(stored.clone());
        block.representations[1].mesh_url = Some(format!("semio-blob:{}:{}b", "a".repeat(64), catalog_bundle::MAX_BYTES));
        let error = puzzle3d_catalog_plan(&block, [0xab; 32]).unwrap_err();
        let notice = semio_s_plugin_block_exchange::PUZZLE_CATALOG_ARCHIVE_LIMIT_NOTICE;
        assert_eq!(error, notice.0);
        assert_eq!(semio_s_plugin_block_exchange::puzzle_catalog_export_fault(error).code.as_str(), notice.0);
        block.representations[1].mesh_url = Some(stored.clone());
        let plan = puzzle3d_catalog_plan(&block, [0xab; 32]).unwrap();
        assert_eq!(plan["version"].as_u64(), Some(1));
        assert_eq!(plan["revision"].as_str(), Some("abababababababababababababababababababababababababababababababab"));
        let entries = plan["entries"].as_array().unwrap();
        assert_eq!(entries[0]["path"].as_str(), Some("catalog.json"));
        assert_eq!(entries[1]["path"].as_str(), Some("meshes/1.glb"));
        assert_eq!(entries[1]["reference"].as_str(), Some(stored.as_str()));
        assert_eq!(entries[2]["path"].as_str(), Some("meshes/3.glb"));
        assert_eq!(entries[2]["base64"].as_str(), block.representations[3].mesh_url.as_deref().and_then(|url| url.strip_prefix(catalog_bundle::GLB_DATA_PREFIX)));
        let plan_manifest = parse(entries[0]["text"].as_str().unwrap(), JsonMemberPolicy::Reject).unwrap();
        let plan_rows = plan_manifest["objectKinds"].as_array().unwrap()[0]["representations"].as_array().unwrap();
        assert_eq!(plan_rows[1]["url"].as_str(), Some("semio-catalog:meshes/1.glb"));
        assert_eq!(plan_rows[3]["url"].as_str(), Some("semio-catalog:meshes/3.glb"));
        assert!(puzzle3d_catalog_json(&block, usize::MAX).is_none());
        assert!(matches!(puzzle3d_catalog_transfer(&block), Err("unavailable-catalog-byte-file")));
        let transfer = puzzle3d_catalog_transfer_with(&block, |url, limit| {
            assert_eq!(url, stored);
            assert!(mesh.len() <= limit);
            Ok(mesh.clone())
        }).unwrap();
        let Puzzle3dCatalogTransfer::Zip(bytes) = transfer else { panic!("stored catalog must be a ZIP"); };
        let archive = catalog_bundle::CatalogBundle::decode(&bytes, maximum).unwrap();
        assert_eq!(archive.meshes[&1], mesh.as_slice());
        let manifest = parse(archive.catalog, JsonMemberPolicy::Reject).unwrap();
        let attached = &manifest["objectKinds"].as_array().unwrap()[0]["representations"].as_array().unwrap()[1];
        assert_eq!(attached["url"].as_str(), Some("semio-catalog:meshes/1.glb"));
        assert_eq!(attached["mime"].as_str(), Some("model/gltf-binary"));
    }

    #[test]
    fn puzzle3d_catalog_projection_preserves_authored_geometry_and_metadata() {
        let fixture = parse(include_str!("📋️catalog.json"), JsonMemberPolicy::Reject).unwrap();
        let source = &fixture["source"];
        let mut block = Block3dSnapshot {
            object_kind: fixture_section(source, "objectKind"),
            representations: fixture_section(source, "representations"),
            vortices: fixture_section(source, "vortices"),
            attributes: fixture_section(source, "attributes"),
            authors: fixture_section(source, "authors"),
            compatibility: fixture_section(source, "compatibility"),
            ..Default::default()
        };
        let vortex_kinds: Vec<semio_s_artifact_block_3d_model::Block3dVortexKind> = fixture_section(source, "vortexKinds");
        semio_s_artifact_block_3d_model::set_vortex_kinds(&mut block, &vortex_kinds);
        let wire = puzzle3d_catalog_fragment(&block);
        assert_eq!(wire, fixture["wire"]);
        let encoded = wire.to_string();
        let limit = encoded.len();
        assert_eq!(puzzle3d_catalog_json(&block, limit).as_deref(), Some(encoded.as_str()));
        assert!(puzzle3d_catalog_json(&block, limit - 1).is_none());
        assert_eq!(fixture["download"]["maximumBytes"].as_u64(), Some(PUZZLE3D_CATALOG_FILE_BYTES as u64));
        assert_eq!(mesh_mime("https://assets.test/window.GLB?version=1#mesh"), "model/gltf-binary");
        assert_eq!(mesh_mime("/mesh/window.gltf#scene"), "model/gltf+json");
        assert_eq!(mesh_mime("/mesh/opaque"), "");

        let metadata = &fixture["metadataTransfer"];
        block.object_kind.variant = metadata["variant"].as_str().map(str::to_owned);
        block.representations[1].attributes = fixture_section(metadata, "representationAttributes");
        let mut vortex_kinds = vortex_kinds;
        vortex_kinds[0].name = metadata["vortexKindName"].as_str().unwrap().into();
        semio_s_artifact_block_3d_model::set_vortex_kinds(&mut block, &vortex_kinds);
        let wire = puzzle3d_catalog_fragment(&block);
        assert_eq!(wire["objectKinds"][0]["variant"], metadata["variant"]);
        assert_eq!(wire["objectKinds"][0]["representations"][1]["attributes"], metadata["representationAttributes"]);
        assert_eq!(wire["vortexKinds"][0]["name"], metadata["vortexKindName"]);
    }
}
