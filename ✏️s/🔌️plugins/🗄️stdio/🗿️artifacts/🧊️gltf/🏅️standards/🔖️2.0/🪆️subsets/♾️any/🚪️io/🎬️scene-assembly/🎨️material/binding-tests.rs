use super::*;

#[test]
fn fixed_binding_slots_match_neutral_order_fixture() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("binding-order.json")).unwrap();
    let names=["baseColorTexture","metallicRoughnessTexture","normalTexture","occlusionTexture","emissiveTexture","clearcoatTexture","clearcoatRoughnessTexture","clearcoatNormalTexture","sheenColorTexture","sheenRoughnessTexture","transmissionTexture","thicknessTexture","specularTexture","specularColorTexture","iridescenceTexture","iridescenceThicknessTexture","anisotropyTexture"];
    for case in fixture["cases"].as_array().unwrap() {
        let mask=case["mask"].as_u64().unwrap();let mut bindings=Bindings::new();
        for (index,slot) in names.into_iter().enumerate(){if mask&(1<<index)!=0{bindings.push(Binding{slot,texture:index,coordinate:0,extensions:None});}}
        let actual:Vec<_>=bindings.items.into_iter().flatten().map(|binding|binding.slot).collect();
        let expected:Vec<_>=case["slots"].as_array().unwrap().iter().map(|slot|slot.as_str().unwrap()).collect();
        assert_eq!(actual,expected);
    }
}

#[test]
fn material_record_retains_all_authored_texture_order() {
    let mut extensions=serde_json::Map::new();
    for (extension,slot) in EXTENSION_TEXTURES {
        let entry=extensions.entry(extension.to_owned()).or_insert_with(||serde_json::json!({}));
        entry.as_object_mut().unwrap().insert(slot.to_owned(),serde_json::json!({"index":0}));
    }
    let document=serde_json::json!({"asset":{"version":"2.0"},"images":[{}],"textures":[{"source":0}],"materials":[{"pbrMetallicRoughness":{"baseColorTexture":{"index":0},"metallicRoughnessTexture":{"index":0}},"normalTexture":{"index":0},"occlusionTexture":{"index":0},"emissiveTexture":{"index":0},"extensions":extensions}]});
    let snapshot=crate::standards::v2_0::subsets::any::io::import::parse_gltf_document(document.to_string().as_bytes()).unwrap();
    let mut findings=Vec::new();let material=record(&snapshot.document,Some(0),1,&[ImageAvailability::Other],"/materials/0",&mut findings);
    let fixture:serde_json::Value=serde_json::from_str(include_str!("binding-order.json")).unwrap();
    let expected:Vec<_>=fixture["cases"].as_array().unwrap().last().unwrap()["slots"].as_array().unwrap().iter().map(|slot|slot.as_str().unwrap()).collect();
    assert_eq!(material.textures.iter().map(|texture|texture.slot).collect::<Vec<_>>(),expected);assert!(findings.is_empty());
}

#[test]
fn webp_fallback_respects_required_extension_and_selected_source() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("fallback-cases.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let required = if case["required"].as_bool().unwrap() { vec!["EXT_texture_webp"] } else { Vec::new() };
        let document = serde_json::json!({"asset":{"version":"2.0"},"extensionsRequired":required,"images":[{},{}],"textures":[{"source":0,"extensions":{"EXT_texture_webp":{"source":1}}}],"materials":[{"pbrMetallicRoughness":{"baseColorTexture":{"index":0}}}]});
        let snapshot = crate::standards::v2_0::subsets::any::io::import::parse_gltf_document(document.to_string().as_bytes()).unwrap();
        let availability = if case["webp"].as_bool().unwrap() { ImageAvailability::Webp } else { ImageAvailability::Missing };
        let mut findings=Vec::new();
        let material=record(&snapshot.document,Some(0),1,&[ImageAvailability::Other,availability],"/materials/0",&mut findings);
        assert_eq!(material.textures.first().map(|texture|texture.image.as_str()),case["expectedImage"].as_str(),"{}",case["name"]);
        assert_eq!(material.textures.first().and_then(|texture|texture.fallback_image.as_deref()),case["fallback"].as_str(),"{}",case["name"]);
    }
}
