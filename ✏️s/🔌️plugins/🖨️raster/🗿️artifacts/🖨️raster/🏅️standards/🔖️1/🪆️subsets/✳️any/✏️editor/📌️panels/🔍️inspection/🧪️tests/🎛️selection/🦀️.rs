//! 🧪️ Shared selection vectors projected into native semantic controls.
use super::*;

/// 🧹️ Returns the values of dropped trees to the arena, as the runtime's maintenance turns do between renders.
fn drain() {
    while !semio_ui_contract::close_ui_value_page_with_grant(64, 4096).expect("value retirement queue stays valid").complete {}
}

/// 🗂️ Every tab that shows controls of the selected layers.
fn tabs(document: &RasterDocument, config: &RasterConfig, ids: &[String], labels: &RasterPlayLabels) -> Vec<BuiltNode> {
    [render(document, config, ids, labels), render_arrange(document, config, ids, labels), render_selection(document, config, ids, labels), render_filter(document, config, ids, labels), render_colors(config, ids, labels)].into_iter().map(Result::unwrap).collect()
}

/// 🔤️ The projections of the tabs under one root, retiring their trees.
fn projected(trees: Vec<BuiltNode>) -> String {
    let children: Vec<String> = trees.into_iter().map(|tree| semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).unwrap()).collect();
    drain();
    format!(r#"{{"key":"","component":{{}},"children":[{}]}}"#, children.join(","))
}

#[test]
fn inspector_stages_every_filter_with_its_authoritative_amount_bounds() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🎚️config/🧪️tests/🧫️fixtures/filter-options.json")).unwrap();
    let mut document = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
    document.layers.push(semio_s_artifact_raster_raster_model::create_layer_of_kind("pixel").expect("a layer kind"));
    let id = layer_node_id(&document.layers[0]).to_owned();
    for labels in [&RasterPlayLabels::NATIVE_EN, &RasterPlayLabels::NATIVE_DE] {
        for row in fixture["cases"].as_array().unwrap() {
            let config = RasterConfig { filter_kind: row["filter"].as_str().unwrap().into(), filter_params: Some(semio_framework_value::DslValue::from(row["params"].clone())), ..Default::default() };
            let tree = tabs(&document, &config, &[id.clone()], labels);
            let text = projected(tree);
            let projection: serde_json::Value = serde_json::from_str(&text).unwrap();
            let mut pending = vec![&projection];
            let mut amount_found = false;
            let mut apply_found = false;
            while let Some(node) = pending.pop() {
                match node["key"].as_str().unwrap_or("") {
                    "raster-inspector.filter-kind.input" => {
                        assert_eq!(node["bindings"][0]["action"]["name"], "setFilterKind");
                        assert_eq!(node["bindings"][0]["trigger"], "change");
                        for filter in fixture["cases"].as_array().unwrap() { assert!(node.to_string().contains(filter["filter"].as_str().unwrap())); }
                    }
                    "raster-inspector.filter-amount.input" => {
                        amount_found = true;
                        let input = row.get("input").unwrap_or(row);
                        assert_eq!(node["component"]["min"].as_f64(), input["min"].as_f64());
                        assert_eq!(node["component"]["max"].as_f64(), input["max"].as_f64());
                        if let Some(value) = input.get("value") { assert_eq!(&node["component"]["value"], value); }
                        assert_eq!(node["bindings"][0]["args"]["name"], input["name"].as_str().unwrap_or("amount"));
                        assert_eq!(node["bindings"][0]["action"]["name"], "setFilterParameter");
                        assert_eq!(node["bindings"][0]["trigger"], "commit");
                    }
                    "raster-inspector.apply-filter" => {
                        apply_found = true;
                        assert_eq!(node["component"]["target"]["activation"], "applyFilter");
                        assert_eq!(node["component"]["target"]["args"]["filter"], "currentFilterConfiguration");
                        assert_eq!(node["component"]["target"]["args"]["params"], serde_json::json!({}));
                    }
                    _ => {}
                }
                pending.extend(node["children"].as_array().unwrap());
            }
            assert_eq!(amount_found, !row["min"].is_null());
            assert!(apply_found);
        }
    }
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
}

#[test]
fn inspector_pixel_actions_match_the_neutral_semantic_contract() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎛️selection/operations.json")).unwrap();
    for kind in ["pixel", "group"] {
        let mut document = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
        document.layers.push(semio_s_artifact_raster_raster_model::create_layer_of_kind(kind).expect("a layer kind"));
        let id = layer_node_id(&document.layers[0]).to_owned();
        for (locale, labels) in [("en", &RasterPlayLabels::NATIVE_EN), ("de", &RasterPlayLabels::NATIVE_DE)] {
            for target in ["pixels", "mask"] {
                let config = RasterConfig { paint_target: target.into(), ..Default::default() };
                let tree = tabs(&document, &config, &[id.clone()], labels);
                let text = projected(tree);
                let projection: serde_json::Value = serde_json::from_str(&text).unwrap();
                for row in fixture["actions"].as_array().unwrap() {
                    let key = format!("raster-inspector.{}", row["key"].as_str().unwrap());
                    let mut pending = vec![&projection];
                    let mut found = false;
                    while let Some(node) = pending.pop() {
                        if node["key"] == key {
                            found = true;
                            assert!(node.to_string().contains(row["labels"][locale].as_str().unwrap()));
                            assert_eq!(node["component"]["target"]["activation"], row["command"]);
                            assert_eq!(node["component"]["target"]["args"]["layerId"], id);
                            for (field, value) in row["args"].as_object().unwrap() { assert_eq!(&node["component"]["target"]["args"][field], value); }
                        }
                        pending.extend(node["children"].as_array().unwrap());
                    }
                    assert_eq!(found, kind == "pixel" || target == "mask" && row["command"] == "fillSelection", "{kind} {target} {key}");
                }
            }
        }
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
    }
}

#[test]
fn inspector_projects_selected_properties_and_foreground_in_both_languages() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎛️selection/🔣️.json")).unwrap();
    let mut document: RasterDocument = semio_framework_pack_json::from_json_str(r#"{"schema":"raster.document","id":"inspection","title":"Inspection","canvas":{"x":-256.0,"y":-256.0,"width":512,"height":512},"layers":[{"kind":"pixel","id":"paint.foreground","name":"123","mask":null,"width":32,"height":32,"imageKey":null},{"kind":"pixel","id":"paint.background","name":"Background","mask":null,"width":64,"height":64,"imageKey":null}]}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for (locale,labels) in [("en",&RasterPlayLabels::NATIVE_EN),("de",&RasterPlayLabels::NATIVE_DE)] {
        for case in fixture["cases"].as_array().unwrap() {
            let ids: Vec<String> = serde_json::from_value(case["selection"].clone()).unwrap();
            if let semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel { mask, .. } = &mut document.layers[0] {
                *mask = case.get("mask").map(|value| semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
            }
            let expected = &fixture["singlePixelSections"][if case.get("mask").is_some() { "masked" } else { "unmasked" }];
            let config = RasterConfig { paint_target: expected["paintTarget"].as_str().unwrap().into(), ..Default::default() };
            let node = tabs(&document, &config, &ids, labels);
            if ids.len() == 1 {
                let mut pending: Vec<&BuiltNode> = node.iter().collect();
                let mut found = 0;
                while let Some(item) = pending.pop() {
                    if let Some(section) = item.key.as_str().strip_prefix(&format!("{ROOT}.")).and_then(|key| expected["sections"].get(key)) {
                        assert_eq!(item.children.len(), section.as_u64().unwrap() as usize, "{}", item.key.as_str());
                        assert!(item.children.len() <= semio_ui_contract::UI_FIXED_LIST_ITEMS);
                        found += 1;
                    }
                    pending.extend(item.children.iter());
                }
                assert_eq!(found, expected["sections"].as_object().unwrap().len());
            }
            let text = projected(node);
            let projection: serde_json::Value = serde_json::from_str(&text).unwrap();
            let mut pending = vec![&projection];
            while let Some(node) = pending.pop() {
                if node["component"]["commit"] == "blur" {
                    assert_eq!(node["bindings"][0]["trigger"], fixture["blurTrigger"], "{}", node["key"]);
                }
                if case.get("mask").is_some() {
                    for control in fixture["maskControls"].as_array().unwrap() {
                        if node["key"] == format!("raster-inspector.{}.input",control["field"].as_str().unwrap()) {
                            assert_eq!(node["bindings"][0]["trigger"],control["trigger"]);
                            assert_eq!(node["bindings"][0]["action"]["name"],"patchLayers");
                            assert_eq!(node["bindings"][0]["args"]["field"],control["field"]);
                            assert!(node.to_string().contains(control["labels"][locale].as_str().unwrap()));
                            if let Some(value)=control.get("value") {assert_eq!(&node["component"]["value"],value);}
                            if let Some(step)=control.get("step") {assert_eq!(&node["component"]["step"],step);}
                        }
                    }
                }
                pending.extend(node["children"].as_array().unwrap());
            }
            let colored = ids.is_empty() || config.paint_target == "pixels";
            assert_eq!(text.contains("setBrushColor"), colored);
            assert_eq!(text.contains(labels.foreground.as_str()), colored);
            assert_eq!(text.contains("patchLayers"), !ids.is_empty());
            for field in case["fields"].as_array().unwrap() {
                assert!(text.contains(&format!("raster-inspector.{}.input", field.as_str().unwrap())), "{text}");
            }
            if ids.len() == 2 { assert!(text.contains(labels.mixed.as_str())); }
            if !ids.is_empty(){for mode in fixture["blendModes"].as_array().unwrap(){assert!(text.contains(mode.as_str().unwrap()),"missing blend option {mode}: {text}");}}
        }
    }
    semio_s_artifact_raster_raster_model::retire_raster_value_cold(document);
}

#[semio_framework_async_macros::async_test]
async fn inspector_mask_dimensions_resolve_the_attached_image() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🎛️selection/🔣️.json")).unwrap();
    let width=fixture["maskImageExtent"]["width"].as_u64().unwrap() as u32;
    let height=fixture["maskImageExtent"]["height"].as_u64().unwrap() as u32;
    let mut encoder=semio_framework_pixels::png_encoding::PngEncodeJob::new(semio_framework_pixels::RasterImage::new(width,height)).unwrap();
    while !encoder.advance().unwrap().done {}
    let bytes=encoder.into_result().unwrap().data;
    let mut document=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
    document.assets.insert("mask".into(),semio_s_artifact_raster_raster_io::mint_raster_asset_child("mask",&semio_s_artifact_raster_raster_model::RasterImageAsset {mime:"image/png".into(),data:bytes})).unwrap();
    let mut layer=semio_s_artifact_raster_raster_model::create_layer_of_kind("pixel").expect("a layer kind");
    if let RasterLayerNode::Pixel {mask,..}=&mut layer {*mask=Some(semio_s_artifact_raster_raster_model::RasterLayerMask {enabled:true,linked:true,invert:false,width:None,height:None,image_key:Some("mask".into()),transform:semio_s_artifact_raster_raster_model::RasterTransform::default()});}
    document.layers.push(layer);
    let resolved=[value(&document.layers[0],"maskWidth",&document),value(&document.layers[0],"maskHeight",&document)];
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
    assert_eq!(resolved,[width.to_string(),height.to_string()]);
}

#[test]
fn inspector_adjustment_parameters_are_localized_bounded_live_controls() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let editing:serde_json::Value=serde_json::from_str(include_str!("../../../../🎛️controls/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../🧬️schema/🧬️mutations/🎛️change-layer-adjustment-parameter/🧪️tests/🔣️.json")).unwrap();
    let mut document=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
    let layer=semio_s_artifact_raster_raster_model::create_layer_of_kind("adjustment").expect("a layer kind");
    let id=layer_node_id(&layer).to_owned();document.layers.push(layer);
    for (locale,labels) in [("en",&RasterPlayLabels::NATIVE_EN),("de",&RasterPlayLabels::NATIVE_DE)] {
        let tree=tabs(&document, &RasterConfig::default(), &[id.clone()], labels);
        let text=projected(tree);
        let projection:serde_json::Value=serde_json::from_str(&text).unwrap();let mut pending=vec![&projection];let mut controls=0;
        while let Some(node)=pending.pop() {
            if let Some(parameter) = ["brightness", "contrast"].into_iter().find(|parameter| node["key"] == format!("raster-inspector.{parameter}.input")) {
                let expected = &editing["adjustmentField"];
                for key in ["min", "max", "step"] { assert_eq!(node["component"][key].as_f64(), expected[key].as_f64()); }
                assert_eq!(node["component"]["value"], "0");
                assert_eq!(node["bindings"][0]["trigger"], expected["trigger"]);
                assert_eq!(node["component"]["commit"], expected["commit"]);
                assert_eq!(node["bindings"][0]["args"]["field"], format!("{parameter}{}", expected["fieldSuffix"].as_str().unwrap()));
                controls += 1;
            }
            pending.extend(node["children"].as_array().unwrap());
        }
        assert_eq!(controls,2);assert!(!text.contains("raster-inspector.transformX.input"));
        for key in ["brightness","contrast"] {assert!(text.contains(fixture["labels"][locale][key].as_str().unwrap()));}
    }
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
}

#[test]
fn inspector_offers_localized_merge_only_for_supported_sibling_selection() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../🎮️commands/🫳️merge-down/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut document=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();document.layers=semio_framework_pack_json::from_json_str(&fixture["cases"][0]["layers"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for (locale,labels) in [("en",&RasterPlayLabels::NATIVE_EN),("de",&RasterPlayLabels::NATIVE_DE)] {
        for ids in [vec!["upper".to_owned()],vec!["outside".to_owned()],vec!["lower".to_owned(),"upper".to_owned()],vec![]] {
            let tree=tabs(&document, &RasterConfig::default(), &ids, labels);
            let mut pending: Vec<&BuiltNode>=tree.iter().collect();let mut disabled=None;
            while let Some(node)=pending.pop() {if node.key.as_str()=="raster-inspector.merge-down" {disabled=Some(node.disabled);}pending.extend(node.children.iter());}
            let text=projected(tree);
            assert_eq!(text.contains("mergeDown"),ids.len()==1);
            if ids.len()==1 {
                assert!(text.contains(fixture["labels"][locale].as_str().unwrap()));assert!(text.contains(fixture["hints"][locale].as_str().unwrap()));
                assert_eq!(disabled,Some(ids!=["upper"]));
            }
        }
    }
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
}

#[test]
fn inspector_offers_every_other_group_as_a_keyboard_drop_target() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let group=|id:&str,children:serde_json::Value|serde_json::json!({"kind":"group","id":id,"name":id,"visible":true,"locked":false,"opacity":1,"blendMode":"normal","transform":{"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":0.0,"d":1.0},"mask":null,"children":children});
    let layers=serde_json::json!([group("home",serde_json::json!([group("moved",serde_json::json!([group("inner",serde_json::json!([]))]))])),group("away",serde_json::json!([]))]);
    let mut document=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();document.layers=semio_framework_pack_json::from_json_str(&layers.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for (labels,title) in [(&RasterPlayLabels::NATIVE_EN,"Move into away"),(&RasterPlayLabels::NATIVE_DE,"In away verschieben")] {
        let tree=tabs(&document,&RasterConfig::default(),&["moved".to_owned()],labels);
        let text=projected(tree);
        assert!(text.contains(title),"{text}");
        for absent in ["move-into.home","move-into.moved","move-into.inner"] {assert!(!text.contains(absent),"{absent}: {text}");}
    }
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
}

#[test]
fn inspector_protection_controls_follow_the_neutral_capabilities() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../../../../../../../🧰️framework/🔨️modules/🗺️surface/🎨️paint/🧪️tests/🧫️fixtures/🔒️protection/🔣️.json")).unwrap();
    let mut document=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();document.layers=semio_framework_pack_json::from_json_str(&fixture["layers"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for labels in [&RasterPlayLabels::NATIVE_EN,&RasterPlayLabels::NATIVE_DE] {
        for case in fixture["cases"].as_array().unwrap() {
            let tree=tabs(&document,&RasterConfig::default(),&[case["id"].as_str().unwrap().into()],labels);
            let mut pending: Vec<&BuiltNode>=tree.iter().collect();let mut lock_found=false;
            while let Some(node)=pending.pop() {
                let key=node.key.as_str();
                let enabled=match key {
                    "raster-inspector.locked.input"=>{lock_found=true;Some(case["expected"]["canChangeLock"].as_bool().unwrap())},
                    "raster-inspector.visible.input"=>Some(true),
                    "raster-inspector.name.input"|"raster-inspector.opacity.input"|"raster-inspector.maskPresent.input"=>Some(case["expected"]["editable"].as_bool().unwrap()),
                    "raster-inspector.transformX.input"|"raster-inspector.transformScaleX.input"|"raster-inspector.transformScaleY.input"|"raster-inspector.transformRotation.input"|"raster-inspector.transformShearX.input"|"raster-inspector.transformSkewY.input"|"raster-inspector.width.input"=>Some(case["expected"]["structural"].as_bool().unwrap()),
                    _=>None,
                };
                if let Some(enabled)=enabled {assert_eq!(node.disabled,!enabled,"{} {key}",case["id"]);}
                pending.extend(node.children.iter());
            }
            let text=projected(tree);
            assert!(lock_found);assert!(text.contains(labels.locked.as_str()));
        }
    }
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
}

#[test]
fn inspector_layer_actions_are_localized_and_protection_aware() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🎛️selection/🔣️.json")).unwrap();
    let protection:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../../../../../../../🧰️framework/🔨️modules/🗺️surface/🎨️paint/🧪️tests/🧫️fixtures/🔒️protection/🔣️.json")).unwrap();
    let mut document=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();document.layers=semio_framework_pack_json::from_json_str(&protection["layers"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for (locale,labels) in [("en",&RasterPlayLabels::NATIVE_EN),("de",&RasterPlayLabels::NATIVE_DE)] {
        for case in protection["cases"].as_array().unwrap() {
            let id=case["id"].as_str().unwrap();
            let tree=tabs(&document, &RasterConfig::default(), &[id.into()], labels);
            for action in fixture["layerActions"].as_array().unwrap() {
                let key=format!("raster-inspector.{}",action["key"].as_str().unwrap());let mut pending: Vec<&BuiltNode>=tree.iter().collect();let mut found=false;
                while let Some(node)=pending.pop() {
                    if node.key.as_str()==key {found=true;let enabled=if action["key"]=="duplicate" {!case["expected"]["inherited"].as_bool().unwrap()}else{case["expected"]["structural"].as_bool().unwrap()};assert_eq!(node.disabled,!enabled,"{id} {key}");}
                    pending.extend(node.children.iter());
                }
                assert!(found,"{key}");
            }
            let text=projected(tree);
            let projection:serde_json::Value=serde_json::from_str(&text).unwrap();let mut pending=vec![&projection];
            while let Some(node)=pending.pop() {
                for action in fixture["layerActions"].as_array().unwrap() {if node["key"]==format!("raster-inspector.{}",action["key"].as_str().unwrap()) {assert_eq!(node["component"]["target"]["activation"],action["command"]);assert_eq!(node["component"]["target"]["args"]["layerId"],id);assert!(node.to_string().contains(action["labels"][locale].as_str().unwrap()));}}
                pending.extend(node["children"].as_array().unwrap());
            }
        }
        for ids in [vec![],vec!["outside".into(),"editable-pixel".into()]] {
            let tree=tabs(&document, &RasterConfig::default(), &ids, labels);let text=projected(tree);assert!(!text.contains("duplicateLayer"));assert!(!text.contains("deleteLayer"));
        }
    }
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
}

#[test]
fn inspector_layer_transform_controls_use_localized_commit_bindings(){
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../🧬️schema/🧬️mutations/📐️change-layer-transform/🧪️tests/🔣️.json")).unwrap();
    for kind in ["pixel","group"] {
        let mut document=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();document.layers.push(semio_s_artifact_raster_raster_model::create_layer_of_kind(kind).expect("a layer kind"));let id=layer_node_id(&document.layers[0]).to_owned();
        for (locale,labels) in [("en",&RasterPlayLabels::NATIVE_EN),("de",&RasterPlayLabels::NATIVE_DE)] {
            let tree=tabs(&document, &RasterConfig::default(), &[id.clone()], labels);
            let text=projected(tree);
            let projection:serde_json::Value=serde_json::from_str(&text).unwrap();let mut pending=vec![&projection];let mut found=0;
            while let Some(node)=pending.pop(){
                for row in fixture["controls"].as_array().unwrap(){let field=row["field"].as_str().unwrap();if node["key"]==format!("raster-inspector.{field}.input"){
                    found+=1;assert_eq!(node["bindings"][0]["trigger"],"commit");assert_eq!(node["bindings"][0]["action"]["name"],"patchLayers");assert_eq!(node["bindings"][0]["args"]["field"],field);assert!(node.to_string().contains(fixture["labels"][locale][field].as_str().unwrap()));
                }}
                pending.extend(node["children"].as_array().unwrap());
            }
            assert_eq!(found,4);
        }
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
    }
}

#[test]
fn inspector_exposes_semantic_selection_actions() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎛️selection/operations.json")).unwrap();
    let mut document = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
    document.layers.push(semio_s_artifact_raster_raster_model::create_layer_of_kind("pixel").expect("a layer kind"));
    let id = layer_node_id(&document.layers[0]).to_owned();
    for (locale, labels) in [("en", &RasterPlayLabels::NATIVE_EN), ("de", &RasterPlayLabels::NATIVE_DE)] {
        let tree = tabs(&document, &RasterConfig::default(), &[id.clone()], labels);
        let text = projected(tree);
        let projection: serde_json::Value = serde_json::from_str(&text).unwrap();
        for row in fixture["selectionActions"].as_array().unwrap() {
            let key = format!("raster-inspector.{}", row["key"].as_str().unwrap());
            let mut pending = vec![&projection];
            let mut found = false;
            while let Some(node) = pending.pop() {
                if node["key"] == key {
                    found = true;
                    assert!(node.to_string().contains(row[locale].as_str().unwrap()));
                    assert_eq!(node["component"]["target"]["activation"], "selectPixels");
                    assert_eq!(node["component"]["target"]["args"]["method"], row["method"]);
                }
                pending.extend(node["children"].as_array().unwrap());
            }
            assert!(found, "{key}");
        }
    }
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
}

#[test]
fn image_panel_offers_the_document_sections_with_any_selection() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎛️selection/image-panel.json")).unwrap();
    let mut document = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
    for kind in ["pixel", "group"] { document.layers.push(semio_s_artifact_raster_raster_model::create_layer_of_kind(kind).expect("a layer kind")); }
    let ids: Vec<String> = document.layers.iter().map(|layer| layer_node_id(layer).to_owned()).collect();
    let tab = image_definition();
    assert_eq!(tab.body_key.as_deref(), fixture["body"].as_str());
    assert!(matches!(&tab.kind, PanelTabKind::App(id) if Some(id.as_str()) == fixture["tab"].as_str()));
    let keys = |tree: &BuiltNode| {
        let mut pending = vec![tree];
        let mut found = Vec::new();
        while let Some(node) = pending.pop() {
            found.push(node.key.as_str().to_owned());
            pending.extend(node.children.iter());
        }
        found
    };
    for (locale, labels) in [("en", &RasterPlayLabels::NATIVE_EN), ("de", &RasterPlayLabels::NATIVE_DE)] {
        for count in fixture["selectedLayers"].as_array().unwrap() {
            let inspector = tabs(&document, &RasterConfig::default(), &ids[..count.as_u64().unwrap() as usize], labels);
            let found: Vec<String> = inspector.iter().flat_map(&keys).collect();
            for section in fixture["sections"].as_array().unwrap() { assert!(!found.contains(&format!("{ROOT}.{}", section["key"].as_str().unwrap())), "{count}"); }
            projected(inspector);
        }
        let tree = render_image(&document, &RasterConfig::default(), labels).unwrap();
        let found = keys(&tree);
        assert!(found.len() <= semio_ui_contract::UI_DOCUMENT_NODES, "{}", found.len());
        for section in fixture["sections"].as_array().unwrap() { assert!(found.contains(&format!("{ROOT}.{}", section["key"].as_str().unwrap()))); }
        for control in fixture["controls"].as_array().unwrap() { assert!(found.contains(&format!("{ROOT}.{}", control.as_str().unwrap())), "{control}"); }
        let text = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).unwrap();
        for section in fixture["sections"].as_array().unwrap() { assert!(text.contains(section[locale].as_str().unwrap()), "{locale}"); }
        for command in fixture["commands"].as_array().unwrap() { assert!(text.contains(command.as_str().unwrap()), "{command}"); }
    }
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
}

#[test]
fn image_panel_view_section_stays_within_its_capacity_however_many_guides_there_are() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    for (guides, unlisted) in [(11_usize, 0_usize), (12, 1), (100, 89)] {
        let mut document = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
        document.guides = (0..guides).map(|index| semio_s_artifact_raster_raster_model::RasterGuide { axis: Default::default(), position: index as f64 }).collect();
        for (labels, more) in [(&RasterPlayLabels::NATIVE_EN, "And {count} more on the canvas"), (&RasterPlayLabels::NATIVE_DE, "Und {count} weitere auf der Arbeitsfläche")] {
            let tree = render_image(&document, &RasterConfig::default(), labels).unwrap();
            let text = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).unwrap();
            let projection: serde_json::Value = serde_json::from_str(&text).unwrap();
            let mut pending = vec![&projection];
            while let Some(node) = pending.pop() {
                let children = node["children"].as_array().map(Vec::as_slice).unwrap_or_default();
                assert!(children.len() <= semio_ui_contract::UI_FIXED_LIST_ITEMS);
                pending.extend(children);
            }
            assert!(text.contains("raster-inspector.clear-guides"));
            assert_eq!(text.contains("raster-inspector.guides-unlisted"), unlisted > 0);
            if unlisted > 0 {
                assert!(text.contains(&more.replace("{count}", &unlisted.to_string())));
            }
        }
    }
}
