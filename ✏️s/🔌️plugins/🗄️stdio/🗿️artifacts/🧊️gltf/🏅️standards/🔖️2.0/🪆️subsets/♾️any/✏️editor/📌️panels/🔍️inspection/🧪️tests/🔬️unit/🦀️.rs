//! 🧪️ Slots that share a picture keep distinct rows, the material of a selection has focus and light kinds are translated.

use super::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document;

#[test]
fn slots_sharing_one_image_have_distinct_picture_keys() {
    let snapshot = parse_gltf_document(br#"{"asset":{"version":"2.0"},"images":[{"uri":"data:image/png;base64,iVBORw0KGgo="}],"textures":[{"source":0}]}"#).expect("opens");
    let keys: Vec<String> = ["metallicRoughness", "occlusion"]
        .iter()
        .flat_map(|slot| slot_rows(&snapshot, "material-0", Locale::En, slot, "a", "b", Some(0)))
        .filter_map(|row| match row {
            Row::Picture { key, .. } => Some(key),
            _ => None,
        })
        .collect();
    assert_eq!(keys, ["slot.metallicRoughness", "slot.occlusion"]);
}

#[test]
fn a_selected_material_has_focus_and_light_kinds_are_german() {
    assert_eq!(focus(&["node-0".to_string(), "material-1".to_string()]), "material-1");
    assert_eq!(focus(&["node-0".to_string()]), "node-0");
    assert_eq!(light_kind("spot", Locale::De), "Spotlicht");
}

#[test]
fn selection_summary_describes_the_focused_fields_and_node_action_scope() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("selection-scope.json")).unwrap();
    let snapshot = parse_gltf_document(fixture["document"].to_string().as_bytes()).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let selected: Vec<String> = serde_json::from_value(case["selected"].clone()).unwrap();
        let indices: Vec<usize> = serde_json::from_value(case["nodes"].clone()).unwrap();
        assert_eq!(chosen_nodes(&snapshot.document, &selected), indices);
        for (locale, lang) in [(Locale::En, "en"), (Locale::De, "de")] {
            let expected: Option<(String, String)> = serde_json::from_value(case[lang].clone()).unwrap();
            let actual = selection_row(&snapshot.document, &selected, &focus(&selected), locale);
            assert_eq!(actual.map(|row| match row {
                Row::Fact(label, value) => (label, value),
                _ => panic!("selection summary is a fact"),
            }), expected, "{selected:?} in {lang}");
        }
    }
}

#[test]
fn document_actions_preserve_export_formats_in_both_languages() {
    for (locale, captions) in [
        (Locale::En, ["Save as .glb", "Save as .gltf"]),
        (Locale::De, ["Als .glb speichern", "Als .gltf speichern"]),
    ] {
        let rows = document_rows(locale);
        for ((key, caption), format) in ["glb", "gltf"].into_iter().zip(captions).zip(["glb", "gltf"]) {
            assert!(rows.iter().any(|row| matches!(row, Row::Button {
                key: id, caption: label, action: "gltfExportFile", args
            } if id == key && label == caption && args == &[("format", format.to_string())])));
        }
    }
}

#[test]
fn perspective_camera_only_offers_automatic_aspect_ratio_in_both_languages() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🎮️commands/🧫️fixtures/🎥️.json")).expect("fixture");
    let snapshot = parse_gltf_document(fixture["document"].to_string().as_bytes()).expect("opens");
    for (locale, expected) in [(Locale::En, "Aspect ratio (blank for automatic)"), (Locale::De, "Seitenverhältnis (leer für automatisch)")] {
        let fields = |index| camera_rows(&snapshot.document, index, locale).into_iter().filter_map(|row| match row {
            Row::Input { caption, value, action: "gltfSetProperty", args, .. } if args.iter().any(|(key, value)| *key == "field" && value == "aspectRatio") => Some((caption, value)),
            _ => None,
        }).collect::<Vec<_>>();
        assert_eq!(fields(0), [(expected.to_string(), "1.5".to_string())]);
        assert!(fields(1).is_empty());
    }
}

#[test]
fn scene_inspector_offers_localized_default_action_for_each_other_scene() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🎮️commands/🧫️fixtures/🎬️.json")).unwrap();
    let snapshot = parse_gltf_document(fixture["switch"]["document"].to_string().as_bytes()).unwrap();
    for (locale, caption) in [(Locale::En, "Set as default scene"), (Locale::De, "Als Standardszene festlegen")] {
        let other = rows(&snapshot, "scene-1", locale);
        assert!(other.iter().any(|row| matches!(row, Row::Button { key, caption: label, action: "gltfSetDefaultScene", args } if key == "scene-1.default" && label == caption && args == &[("id", "scene-1".to_string())])));
        assert!(!rows(&snapshot, "scene-0", locale).iter().any(|row| matches!(row, Row::Button { action: "gltfSetDefaultScene", .. })));
    }
}

#[test]
fn embedded_images_with_generic_uri_keep_picture_and_localized_caption() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("generic-image.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let snapshot=parse_gltf_document(case["document"].to_string().as_bytes()).unwrap();
        for (locale,caption) in [(Locale::En,"Image 0"),(Locale::De,"Bild 0")] {
            let expected=case["thumbnail"].as_str().unwrap();
            assert!(matches!(picture(&snapshot,"image",0,locale),Some(Row::Picture{caption:label,source,..}) if label==caption && source==expected));
            assert!(slot_rows(&snapshot,"material-0",locale,"baseColor","Base colour texture","Grundfarbtextur",Some(0)).into_iter().any(|row|matches!(row,Row::Picture{source,..} if source==expected)));
        }
    }
}

#[test]
fn webp_texture_preview_uses_scene_selection_and_available_fallback() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("webp-preview.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut images=Vec::new();
        for image in case["images"].as_array().unwrap() {
            let mut bytes=vec![0u8;image["length"].as_u64().unwrap() as usize];
            let header=semio_framework_io_base64::base64_standard_decode(image["header"].as_str().unwrap()).unwrap();bytes[..header.len()].copy_from_slice(&header);
            images.push(serde_json::json!({"uri":format!("data:{};base64,{}",image["mime"].as_str().unwrap(),semio_framework_io_base64::base64_standard_encode(&bytes))}));
        }
        let mut texture=serde_json::json!({"extensions":{"EXT_texture_webp":{"source":case["extension"]}}});
        if !case["core"].is_null(){texture["source"]=case["core"].clone();}
        let document=serde_json::json!({"asset":{"version":"2.0"},"images":images,"textures":[texture]});
        let snapshot=parse_gltf_document(document.to_string().as_bytes()).unwrap();
        let selected=semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::texture_image_data(&snapshot,0).map(|(index,_,_)|index as u64);
        assert_eq!(selected,case["scene"].as_u64(),"{}",case["name"]);
        for locale in [Locale::En,Locale::De] {
            let expected=case["preview"].as_str();
            let picture_source=|row|if let Row::Picture{source,..}=row{Some(source)}else{None};
            assert_eq!(texture_rows(&snapshot,"texture-0",0,locale).into_iter().find_map(picture_source).as_deref(),expected,"{}",case["name"]);
            assert_eq!(slot_rows(&snapshot,"material-0",locale,"baseColor","Base colour","Grundfarbe",Some(0)).into_iter().find_map(picture_source).as_deref(),expected,"{}",case["name"]);
        }
    }
}

#[test]
fn only_unsupported_required_extensions_are_noticed_in_the_inspector() {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::{self, GltfSeverity};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("basisu-required.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let snapshot = parse_gltf_document(case["document"].to_string().as_bytes()).unwrap();
        let notice = |locale| required_extension_notices(&snapshot.document, locale);
        assert_eq!(notice(Locale::En), case["noticesEn"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_string()).collect::<Vec<_>>(), "{}", case["name"]);
        assert_eq!(notice(Locale::De), case["noticesDe"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_string()).collect::<Vec<_>>(), "{}", case["name"]);
        let assembly = scene_assembly::assemble(&snapshot, None);
        let finding = assembly.findings.iter().find(|finding| finding.code == case["finding"].as_str().unwrap()).expect("extension finding");
        let severity = if finding.severity == GltfSeverity::Error { "error" } else if finding.severity == GltfSeverity::Info { "info" } else { "warning" };
        assert_eq!(severity, case["severity"].as_str().unwrap());
        let selected = scene_assembly::texture_image_data(&snapshot, 0).map(|(index, _, _)| index as u64);
        assert_eq!(selected, case["selectedCore"].as_u64(), "{}", case["name"]);
    }
}

#[test]
fn morph_sliders_joints_slot_pickers_and_variants_are_offered_in_both_languages() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🦴️rig.json")).unwrap();
    let snapshot = parse_gltf_document(law["document"].to_string().as_bytes()).unwrap();
    let strings = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_string()).collect::<Vec<_>>();
    for (locale, key) in [(Locale::En, "En"), (Locale::De, "De")] {
        let expected = &law["languages"][key];
        let node = rows(&snapshot, "node-0", locale);
        let sliders: Vec<(String, f64)> = node.iter().filter_map(|row| match row { Row::Slider { caption, value, action: "gltfSetProperty", .. } => Some((caption.clone(), *value)), _ => None }).collect();
        assert_eq!(sliders.iter().map(|(caption, _)| caption.clone()).collect::<Vec<_>>(), strings(&expected["morph"]));
        assert_eq!(serde_json::json!(sliders.iter().map(|(_, value)| *value).collect::<Vec<_>>()), serde_json::json!(law["weights"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect::<Vec<_>>()));
        let joints: Vec<(String, String)> = node.iter().filter_map(|row| match row { Row::Button { caption, action: "interactionSelect", args, .. } => Some((caption.clone(), args[1].1.clone())), _ => None }).collect();
        assert_eq!(joints.iter().map(|(caption, _)| caption.clone()).collect::<Vec<_>>(), strings(&expected["skin"]));
        for ((_, targets), target) in joints.iter().zip(strings(&law["targets"])) {
            assert_eq!(serde_json::from_str::<serde_json::Value>(targets).unwrap(), serde_json::json!([{"granularity": "entity", "id": target}]));
        }
        assert!(node.iter().any(|row| matches!(row, Row::Button { caption, .. } if caption == expected["variant"].as_str().unwrap())));
        let material = rows(&snapshot, "material-0", locale);
        assert!(material.iter().any(|row| matches!(row, Row::Select { key, caption, value, options, action: "gltfSetTexture", .. }
            if key == "slot.clearcoat" && caption == expected["slot"].as_str().unwrap() && value == "none" && options == &[("none".to_string(), expected["none"].as_str().unwrap().to_string()), ("0".to_string(), "Freckles".to_string())])));
        assert_eq!(material.iter().filter(|row| matches!(row, Row::Select { action: "gltfSetTexture", .. })).count(), TEXTURE_SLOTS.len());
    }
}

#[test]
fn a_picker_past_the_select_capacity_keeps_the_current_entry_and_takes_a_number() {
    let rows = picker(Locale::En, "k".into(), "c".into(), Some(90), 100, |at| at.to_string(), "None", "gltfSetTexture", Vec::new());
    let [Row::Select { value, options, .. }, Row::Input { .. }] = rows.as_slice() else { panic!("expected a select and a number") };
    assert_eq!((value.as_str(), options.len()), ("90", 32));
    assert!(options.iter().any(|(option, _)| option == "90"));
}

#[test]
fn morph_animation_actions_follow_node_and_clip_context(){
    let snapshot=parse_gltf_document(br#"{"asset":{"version":"2.0"},"nodes":[{"mesh":0},{}],"meshes":[{"primitives":[{"attributes":{},"targets":[{},{}]}]}],"animations":[{}]}"#).unwrap();
    for (locale,caption) in [(Locale::En,"Animate morph weights"),(Locale::De,"Morph-Gewichte animieren")]{
        assert!(node_rows(&snapshot.document,"node-0",0,locale).iter().any(|row|matches!(row,Row::Button{caption:label,action:"gltfAddWeightsAnimation",..} if label==caption)));
        assert!(!node_rows(&snapshot.document,"node-1",1,locale).iter().any(|row|matches!(row,Row::Button{action:"gltfAddWeightsAnimation",..})));
        assert!(animation_rows(&snapshot.document,"animation-0",0,locale).iter().any(|row|matches!(row,Row::Input{action:"gltfAppendWeightsTrack",..})));
    }
}
