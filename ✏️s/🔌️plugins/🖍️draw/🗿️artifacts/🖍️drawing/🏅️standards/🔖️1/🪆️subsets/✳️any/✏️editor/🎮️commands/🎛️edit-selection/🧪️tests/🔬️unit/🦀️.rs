//! 🧪️ Selection operations must produce the language-neutral document outcomes.
use semio_framework_test_fixtures::fixture_text;

#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::{drawing_layer_is_locked, find_drawing_layer, find_drawing_layer_location, layer_base, selected_drawing_layers};
#[allow(unused_imports)] #[cfg(test)] use semio_s_artifact_draw_drawing_model::layer_base_mut;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
#[allow(unused_imports)] use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_editor_commands::edit_selection::*;

#[test]
fn shape_conversion_fixtures_preserve_identity_style_transform_and_order() {
    let cases:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🎛️edit-selection/🧪️tests/🧫️fixtures/🛤️to-path/🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let mut value=serde_json::to_value(semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Original")).to_string().into()).expect("nonempty authored identity"), "Original")).unwrap();
        let kind=case["kind"].as_str().unwrap();
        value["shapeKind"]=case["kind"].clone();
        value[kind]=case["geometry"].clone();
        let mut layer:DrawingLayerNode=serde_json::from_value(value).unwrap();
        layer_base_mut(&mut layer).id="converted".into();
        layer_base_mut(&mut layer).transform.x=23.0;
        layer_base_mut(&mut layer).transform.scale_x=2.0;
        layer_base_mut(&mut layer).opacity=0.4;
        let original=layer_base(&layer).clone();
        let mut document=DrawingSnapshot { layers:vec![semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Behind")).to_string().into()).expect("nonempty authored identity"), "Behind"),layer,semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Ahead")).to_string().into()).expect("nonempty authored identity"), "Ahead")].into(),..Default::default() };
        let order=document.layers.iter().map(|layer|layer_base(layer).id.clone()).collect::<Vec<_>>();
        let mutations=admitted_plan(&document,&["converted".into()],"toPath").unwrap();
        assert_eq!(mutations.len(),2);
        for mutation in mutations { semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut document,&mutation).unwrap(); }
        assert_eq!(document.layers.iter().map(|layer|layer_base(layer).id.clone()).collect::<Vec<_>>(),order);
        let DrawingLayerNode::Path(path)=&document.layers[1] else { panic!("Expected path") };
        assert_eq!(path.base,original);
        assert_eq!(path.segments,serde_json::from_value::<Vec<semio_s_artifact_draw_drawing_model::PathSegment>>(case["segments"].clone()).unwrap().into());
        assert!(admitted_plan(&document,&["converted".into()],"toPath").unwrap().is_empty());
    }
}

#[test]
fn conversion_preserves_distinct_parents_and_rejects_locked_or_unsupported_selections() {
    let mut a=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("First")).to_string().into()).expect("nonempty authored identity"), "First");
    layer_base_mut(&mut a).id="a".into();
    let mut b=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Second")).to_string().into()).expect("nonempty authored identity"), "Second");
    layer_base_mut(&mut b).id="b".into();
    let mut group=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Nested")).to_string().into()).expect("nonempty authored identity"), "Nested");
    layer_base_mut(&mut group).id="group".into();
    let DrawingLayerNode::Group(body)=&mut group else { unreachable!() };
    body.children.push(b);
    let original=DrawingSnapshot { layers:vec![a,group].into(),..Default::default() };
    let ids=vec!["a".into(),"b".into()];
    let mut converted=original.clone();
    for mutation in admitted_plan(&original,&ids,"toPath").unwrap() { semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut converted,&mutation).unwrap(); }
    for id in &ids {
        assert!(matches!(find_drawing_layer(&converted,id),Some(DrawingLayerNode::Path(_))));
        assert_eq!(find_drawing_layer_location(&original,id).unwrap().parent_id,find_drawing_layer_location(&converted,id).unwrap().parent_id);
    }
    assert!(admitted_plan(&original,&["a".into(),"group".into()],"toPath").is_err());
    let mut locked=original.clone();
    layer_base_mut(&mut locked.layers[1]).locked=true;
    assert!(admitted_plan(&locked,&ids,"toPath").is_err());
}
#[test]
fn selection_operation_fixtures() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🎛️edit-selection/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let layers = fixture["layers"].as_array().unwrap().iter().map(|value| {
        let mut layer = semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(((value["id"].as_str().unwrap())).to_string().into()).expect("nonempty authored identity"), value["id"].as_str().unwrap());
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).id = value["id"].as_str().unwrap().into();
        if let DrawingLayerNode::Shape(shape) = &mut layer { shape.rect = Some(semio_s_artifact_draw_drawing_model::DrawingRect { x: value["x"].as_f64().unwrap(), y: value["y"].as_f64().unwrap(), width: value["width"].as_f64().unwrap(), height: value["height"].as_f64().unwrap() }); }
        layer
    }).collect();
    let document = DrawingSnapshot { layers, ..Default::default() };
    for case in fixture["cases"].as_array().unwrap() {
        let ids = serde_json::from_value::<Vec<String>>(case["ids"].clone()).unwrap();
        let operations = admitted_plan(&document, &ids, case["operation"].as_str().unwrap()).unwrap();
        let mut output = document.clone();
        for operation in operations { semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut output, &operation).unwrap(); }
        if let Some(count) = case["rootCount"].as_u64() { assert_eq!(output.layers.len(), count as usize, "{case}"); }
        if let Some(order) = case["order"].as_array() { assert_eq!(output.layers.iter().map(|layer| layer_base(layer).id.to_string_owner()).collect::<Vec<_>>(), order.iter().map(|id| id.as_str().unwrap()).collect::<Vec<_>>(), "{case}"); }
        if let Some(bounds) = case["bounds"].as_array() {
            for (layer, expected) in output.layers.iter().zip(bounds) {
                let actual = semio_s_artifact_draw_drawing_geometry::drawing_layer_world_bounds(layer).unwrap();
                let expected: (f64,f64,f64,f64) = serde_json::from_value(expected.clone()).unwrap();
                assert_eq!(actual, expected, "{case}");
            }
        }
    }
}

#[test]
fn repeated_duplication_preserves_unique_descendant_ids() {
    let child = semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Child")).to_string().into()).expect("nonempty authored identity"), "Child");
    let mut group = semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Group")).to_string().into()).expect("nonempty authored identity"), "Group");
    if let DrawingLayerNode::Group(body) = &mut group { body.children.push(child); }
    let id = layer_base(&group).id.clone();
    let mut document = DrawingSnapshot { layers: vec![group].into(), ..Default::default() };
    for _ in 0..2 {
        for mutation in admitted_plan(&document, &[id.to_string_owner()], "duplicate").unwrap() { semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut document, &mutation).unwrap(); }
    }
    let ids = document.layers.iter().flat_map(|layer| match layer { DrawingLayerNode::Group(group) => vec![group.base.id.clone(), layer_base(&group.children[0]).id.clone()], _ => unreachable!() }).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids.len(), 6);
}

#[test]
fn arrangement_preserves_ancestor_coordinates_and_atomicity() {
    fn node(value:&serde_json::Value)->DrawingLayerNode {
        let id=value["id"].as_str().unwrap();
        let mut layer=if let Some(children)=value["children"].as_array() {
            let mut layer=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(((id)).to_string().into()).expect("nonempty authored identity"), id);
            let DrawingLayerNode::Group(group)=&mut layer else {unreachable!()};
            group.children=children.iter().map(node).collect();layer
        }else {
            let mut layer=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(((id)).to_string().into()).expect("nonempty authored identity"), id);
            let DrawingLayerNode::Shape(shape)=&mut layer else {unreachable!()};
            let [x,y,width,height]:[f64;4]=serde_json::from_value(value["rect"].clone()).unwrap();
            shape.rect=Some(semio_s_artifact_draw_drawing_model::DrawingRect {x,y,width,height});layer
        };
        let base=layer_base_mut(&mut layer);base.id=id.into();
        base.locked=value["locked"].as_bool().unwrap_or(false);
        let t=&value["transform"];
        base.transform=semio_s_artifact_draw_drawing_model::DrawingTransform {x:t["x"].as_f64().unwrap_or(0.0),y:t["y"].as_f64().unwrap_or(0.0),scale_x:t["scaleX"].as_f64().unwrap_or(1.0),scale_y:t["scaleY"].as_f64().unwrap_or(1.0),rotation:t["rotation"].as_f64().unwrap_or(0.0),shear:t["shear"].as_f64().unwrap_or(0.0)};
        layer
    }
    fn visit(layers:&semio_framework_value_persistent::list::PagedList<DrawingLayerNode,{usize::MAX}>,parent:[f64;6],actual:&mut std::collections::BTreeMap<String,[f64;4]>) {
        for layer in layers {
            let base=layer_base(layer);
            if let DrawingLayerNode::Group(group)=layer {
                visit(&group.children,semio_s_artifact_draw_drawing_geometry::multiply(parent,semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&base.transform)),actual);
            }else {
                let (x,y,width,height)=semio_s_artifact_draw_drawing_geometry::drawing_layer_bounds_with_parent(layer,parent).unwrap();
                actual.insert(base.id.to_string_owner(),[x,y,width,height]);
            }
        }
    }
    let cases:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🎛️edit-selection/🧪️tests/🧫️fixtures/🌍️arrangement/🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let document=DrawingSnapshot {layers:case["nodes"].as_array().unwrap().iter().map(node).collect(),..Default::default()};
        let saved=document.clone();
        let ids=serde_json::from_value::<Vec<String>>(case["ids"].clone()).unwrap();
        let result=admitted_plan(&document,&ids,case["operation"].as_str().unwrap());
        assert_eq!(document,saved);
        if case["after"].is_null() {assert!(result.is_err(),"{}",case["name"]);continue;}
        let mutations=result.unwrap();
        let mut output=document.clone();
        for mutation in mutations {semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut output,&mutation).unwrap();}
        let mut actual=std::collections::BTreeMap::new();visit(&output.layers,[1.0,0.0,0.0,1.0,0.0,0.0],&mut actual);
        let expected:std::collections::BTreeMap<String,[f64;4]>=serde_json::from_value(case["after"].clone()).unwrap();
        assert_eq!(actual.len(),expected.len());
        for (id,bounds) in expected {for (a,b) in actual[&id].iter().zip(bounds) {assert!((a-b).abs()<1e-9,"{} {id}: {a} != {b}",case["name"]);}}
    }
}

#[test]
fn layer_stack_steps_match_shared_order_in_root_and_group() {
    let cases:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🎛️edit-selection/🗂️stack/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {for nested in [false,true] {
        let layers=case["order"].as_array().unwrap().iter().map(|id| {
            let mut layer=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(((id.as_str().unwrap())).to_string().into()).expect("nonempty authored identity"), id.as_str().unwrap());
            layer_base_mut(&mut layer).id=id.as_str().unwrap().into();layer
        }).collect::<Vec<_>>();
        let layers=if nested {
            let mut layer=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Parent")).to_string().into()).expect("nonempty authored identity"), "Parent");
            let DrawingLayerNode::Group(group)=&mut layer else {unreachable!()};
            group.base.id="parent".into();group.children=layers.into();vec![layer]
        }else {layers};
        let document=DrawingSnapshot {layers:layers.into_iter().collect(),..Default::default()};
        let saved=document.clone();
        let ids:Vec<String>=serde_json::from_value(case["ids"].clone()).unwrap();
        let mutations=admitted_plan(&document,&ids,case["operation"].as_str().unwrap()).unwrap();
        assert_eq!(document,saved);
        if case["order"]==case["after"] {assert!(mutations.is_empty(),"{}",case["name"]);}
        let mut output=document.clone();
        for mutation in mutations {semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut output,&mutation).unwrap();}
        let layers=if nested {let DrawingLayerNode::Group(group)=&output.layers[0] else {unreachable!()}; &group.children}else {&output.layers};
        assert_eq!(layers.iter().map(|layer|layer_base(layer).id.to_string_owner()).collect::<Vec<_>>(),case["after"].as_array().unwrap().iter().map(|id|id.as_str().unwrap()).collect::<Vec<_>>(),"{}",case["name"]);
    }}
}

#[test]
fn ungroup_matches_shared_structure_transform_and_selection_cases() {
    let cases:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🎛️edit-selection/🧩️ungroup/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let document=DrawingSnapshot {layers:serde_json::from_value(case["before"].clone()).unwrap(),..Default::default()};
        let saved=document.clone();
        let ids:Vec<String>=serde_json::from_value(case["ids"].clone()).unwrap();
        let result=semio_s_artifact_draw_drawing_editor_commands::edit_selection::ungroup::plan(&document,&ids);
        assert_eq!(document,saved);
        if case["error"]==true {assert!(result.is_err(),"{}",case["name"]);continue;}
        let (mutations,selection)=result.unwrap();
        assert_eq!(selection,serde_json::from_value::<Vec<String>>(case["selection"].clone()).unwrap());
        let mut output=document.clone();
        for mutation in mutations {semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut output,&mutation).unwrap();}
        assert_eq!(output.layers.iter().map(|layer|layer_base(layer).id.to_string_owner()).collect::<Vec<_>>(),case["order"].as_array().unwrap().iter().map(|id|id.as_str().unwrap()).collect::<Vec<_>>());
        for (id,expected) in case["matrices"].as_object().unwrap() {
            let base=layer_base(find_drawing_layer(&output,id).unwrap());
            let matrix=semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&base.transform);
            let expected:[f64;6]=serde_json::from_value(expected.clone()).unwrap();
            for (a,b) in matrix.iter().zip(expected) {assert!((a-b).abs()<1e-9,"{} {id}: {a} != {b}",case["name"]);}
            assert_eq!(base.visible,!case["hidden"].as_array().unwrap().iter().any(|value|value==id));
        }
        if case["name"]=="reflected-sheared-group" {assert!(layer_base(find_drawing_layer(&output,"a").unwrap()).locked);}
    }
}

#[test]
fn ungroup_refuses_explicit_isolation_even_at_normal_blend_and_unit_opacity() {
    let mut layer=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Isolated")).to_string().into()).expect("nonempty authored identity"), "Isolated");
    let semio_s_artifact_draw_drawing_model::DrawingLayerNode::Group(group)=&mut layer else {unreachable!()};group.isolation=true;group.base.id="group".into();
    let document=semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot {layers:vec![layer].into(),..Default::default()};
    assert!(admitted_plan(&document,&["group".into()],"ungroup").is_err());
}

/// 🧱️ One rectangle layer with the given identity and flags.
fn flagged(id:&str,visible:bool,locked:bool)->DrawingLayerNode {
    let mut layer=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(id.to_string().into()).expect("nonempty authored identity"),id);
    let base=semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer);
    base.id=id.into();
    base.visible=visible;
    base.locked=locked;
    layer
}

/// 🌳️ Builds the reach fixture's layer tree.
fn reach_layer(value:&serde_json::Value)->DrawingLayerNode {
    let id=value["id"].as_str().unwrap();
    let Some(children)=value["children"].as_array() else {return flagged(id,value["visible"].as_bool().unwrap(),value["locked"].as_bool().unwrap());};
    let mut group=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(id.to_string().into()).expect("nonempty authored identity"),id);
    let DrawingLayerNode::Group(body)=&mut group else {unreachable!()};
    body.base.id=id.into();
    for child in children {body.children.push(reach_layer(child));}
    group
}

#[test]
fn whole_selection_reach_fixtures() {
    let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🎛️edit-selection/🎯️reach/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let document=DrawingSnapshot {layers:fixture["layers"].as_array().unwrap().iter().map(reach_layer).collect::<Vec<_>>().into(),..Default::default()};
    assert_eq!(reach::select_all(&document),serde_json::from_value::<Vec<String>>(fixture["selectAll"].clone()).unwrap());
    for case in fixture["invert"].as_array().unwrap() {
        let selected=serde_json::from_value::<Vec<String>>(case["selected"].clone()).unwrap();
        assert_eq!(reach::invert(&document,&selected),serde_json::from_value::<Vec<String>>(case["expected"].clone()).unwrap(),"{case}");
    }
}

#[test]
fn mirrors_and_quarter_turns_move_world_points_by_the_fixture_orientation() {
    use semio_s_artifact_draw_drawing_geometry::multiply;
    use semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix;
    let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🎛️edit-selection/🔄️orient/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let bounds:[f64;4]=serde_json::from_value(fixture["bounds"].clone()).unwrap();
    let points:Vec<[f64;2]>=serde_json::from_value(fixture["points"].clone()).unwrap();
    let map=|matrix:[f64;6],[x,y]:[f64;2]|[matrix[0]*x+matrix[2]*y+matrix[4],matrix[1]*x+matrix[3]*y+matrix[5]];
    for operation in fixture["operations"].as_array().unwrap() {
        let operation=operation.as_str().unwrap();
        let world=orient::orientation(operation,bounds).unwrap();
        assert_eq!(map(world,[bounds[0],bounds[1]]),serde_json::from_value::<[f64;2]>(fixture["corner"][operation].clone()).unwrap());
        for item in fixture["items"].as_array().unwrap() {
            let parent:[f64;6]=serde_json::from_value(item["parent"].clone()).unwrap();
            let number=|key:&str|item["transform"][key].as_f64().unwrap();
            let local=semio_s_artifact_draw_drawing_model::DrawingTransform {x:number("x"),y:number("y"),scale_x:number("scaleX"),scale_y:number("scaleY"),rotation:number("rotation"),shear:number("shear")};
            let turned=orient::reorient(&local,parent,world).unwrap();
            for point in &points {
                let before=multiply(parent,drawing_transform_to_matrix(&local));
                let after=multiply(parent,drawing_transform_to_matrix(&turned));
                let (actual,expected)=(map(after,*point),map(world,map(before,*point)));
                assert!((actual[0]-expected[0]).abs()<1e-9&&(actual[1]-expected[1]).abs()<1e-9,"{operation} {item}");
            }
        }
    }
    assert!(orient::reorient(&semio_s_artifact_draw_drawing_model::DrawingTransform {x:0.0,y:0.0,scale_x:1.0,scale_y:1.0,rotation:0.0,shear:0.0},[1.0,1.0,1.0,1.0,0.0,0.0],[1.0,0.0,0.0,1.0,0.0,0.0]).is_none());
}

#[test]
fn lock_hide_and_release_touch_only_layers_that_change() {
    let original=DrawingSnapshot {layers:vec![flagged("free",true,false),flagged("hidden",false,false),flagged("locked",true,true)].into(),..Default::default()};
    let flags=|document:&DrawingSnapshot|document.layers.iter().map(|layer|(layer_base(layer).visible,layer_base(layer).locked)).collect::<Vec<_>>();
    let after=|operation:&str,ids:&[String]| {
        let mut document=original.clone();
        for mutation in admitted_plan(&original,ids,operation).unwrap() {semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut document,&mutation).unwrap();}
        flags(&document)
    };
    assert_eq!(after("lock",&["free".into(),"locked".into()]),vec![(true,true),(false,false),(true,true)]);
    assert_eq!(after("hide",&["free".into()]),vec![(false,false),(false,false),(true,true)]);
    assert_eq!(after("unlockAll",&[]),vec![(true,false),(false,false),(true,false)]);
    assert_eq!(after("showAll",&[]),vec![(true,false),(true,false),(true,true)]);
    assert!(admitted_plan(&original,&["locked".into()],"hide").is_err());
    assert!(admitted_plan(&original,&["locked".into()],"flipHorizontal").is_err());
    assert!(admitted_plan(&original,&["hidden".into()],"rotateRight90").is_err());
}

fn admitted_plan(document:&semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot,ids:&[String],operation:&str)->Result<Vec<semio_s_artifact_draw_drawing_mutations::DrawingMutation>,semio_plugin::Fault>{let admission=semio_s_artifact_draw_drawing_editor::identity_test::operation();let mut observer=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(1024*1024,&mut observer);semio_s_artifact_draw_drawing_editor_commands::edit_selection::plan(document,ids,operation,&admission,&mut control)}

#[test]
fn text_attaches_to_the_selected_shape_and_detaches_again() {
    let law:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🎛️edit-selection/🧪️tests/🧫️fixtures/🧵️text-path/🔣️.json")).unwrap();
    let identity=|id:&str|semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(id.to_string().into()).expect("nonempty authored identity");
    let mut guide=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(identity("p"),"p");layer_base_mut(&mut guide).id="p".into();
    let mut text=semio_s_artifact_draw_drawing_model::create_drawing_text_layer(identity("t"),"t");layer_base_mut(&mut text).id="t".into();
    let mut other=semio_s_artifact_draw_drawing_model::create_drawing_text_layer(identity("u"),"u");layer_base_mut(&mut other).id="u".into();
    let mut document=DrawingSnapshot{layers:vec![guide,text,other].into(),..Default::default()};
    let ids=|value:&serde_json::Value|serde_json::from_value::<Vec<String>>(value.clone()).unwrap();
    for rejected in law["rejected"].as_array().unwrap(){assert!(admitted_plan(&document,&ids(rejected),"attachTextToPath").is_err(),"{rejected}");}
    assert!(admitted_plan(&document,&["t".into()],"detachTextFromPath").is_err());
    let path=|document:&DrawingSnapshot|match find_drawing_layer(document,"t"){Some(DrawingLayerNode::Text(text))=>text.path.clone(),_=>panic!("Expected text")};
    for mutation in admitted_plan(&document,&ids(&law["attach"]["ids"]),"attachTextToPath").unwrap(){semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut document,&mutation).unwrap();}
    assert_eq!(serde_json::to_value(path(&document)).unwrap()["layerId"],law["attach"]["path"]["layerId"]);
    assert_eq!(path(&document).unwrap().start_offset,law["attach"]["path"]["startOffset"].as_f64().unwrap());
    assert_eq!(path(&document).unwrap().side.as_str(),law["attach"]["path"]["side"].as_str().unwrap());
    for mutation in admitted_plan(&document,&["t".into()],"detachTextFromPath").unwrap(){semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut document,&mutation).unwrap();}
    assert!(path(&document).is_none());
}

#[test]
fn duplicate_selection_uses_root_identity_assignments() {
    let rows:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🎛️edit-selection/📋️duplicate/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mutations:Vec<DrawingMutation>=serde_json::from_value(row["mutations"].clone()).unwrap();
        let ids:Vec<String>=serde_json::from_value(row["ids"].clone()).unwrap();
        let selected=duplicate_selection(&mutations,&ids);
        if row["selection"].is_null(){assert!(selected.is_err(),"{}",row["name"]);}else{assert_eq!(selected.unwrap(),serde_json::from_value::<Vec<String>>(row["selection"].clone()).unwrap(),"{}",row["name"]);}
    }
}

#[test]
fn duplicate_cross_root_text_repairs_replay_and_undo() {
    fn node(row:&serde_json::Value)->DrawingLayerNode {
        let id=row["id"].as_str().unwrap();let identity=semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(id.to_string().into()).unwrap();
        let mut result=match row["kind"].as_str().unwrap() {
            "path"=>semio_s_artifact_draw_drawing_model::create_drawing_path_layer(identity,id,Vec::new().into()),
            "shape"=>semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(identity,id),
            "text"=>{let mut result=semio_s_artifact_draw_drawing_model::create_drawing_text_layer(identity,id);let DrawingLayerNode::Text(text)=&mut result else {unreachable!()};text.path=Some(serde_json::from_value(row["path"].clone()).unwrap());result},
            "group"=>{let mut result=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(identity,id);let DrawingLayerNode::Group(group)=&mut result else {unreachable!()};group.children=row["children"].as_array().unwrap().iter().map(node).collect();result},
            _=>unreachable!(),
        };
        layer_base_mut(&mut result).id=id.into();result
    }
    let rows:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🎛️edit-selection/📋️duplicate/🧪️tests/🧫️fixtures/cross-root.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let before=DrawingSnapshot {layers:row["roots"].as_array().unwrap().iter().map(node).collect(),..Default::default()};
        let ids:Vec<String>=row["roots"].as_array().unwrap().iter().map(|root|root["id"].as_str().unwrap().to_string()).collect();
        let mutations=admitted_plan(&before,&ids,"duplicate").unwrap();
        let mut actual=std::collections::BTreeMap::new();let mut repairs=Vec::new();let mut saw_repair=false;
        for mutation in &mutations {match mutation {
            DrawingMutation::DuplicateLayer(copy)=>{assert!(!saw_repair);for assignment in &copy.identities {actual.insert(assignment.source.to_string_owner(),assignment.target.to_string_owner());}},
            DrawingMutation::ReplaceTextPath(repair)=>{saw_repair=true;repairs.push(repair);},_=>panic!("unexpected duplicate mutation"),
        }}
        let expected=row["repairs"].as_array().unwrap();assert_eq!(repairs.len(),expected.len(),"{}",row["name"]);
        for (repair,wanted) in repairs.iter().zip(expected) {
            let source=|target:&str|row["copies"].as_array().unwrap().iter().flat_map(|copy|copy["identities"].as_array().unwrap()).find(|id|id["target"]==target).unwrap()["source"].as_str().unwrap().to_string();
            let text=source(wanted["layerId"].as_str().unwrap());let guide=source(wanted["path"]["layerId"].as_str().unwrap());
            assert!(repair.layer_id.eq_str(&actual[&text]));let path=repair.path.as_ref().unwrap();assert!(path.layer_id.eq_str(&actual[&guide]));
            assert_eq!(path.start_offset,wanted["path"]["startOffset"].as_f64().unwrap());assert_eq!(path.side.as_str(),wanted["path"]["side"].as_str().unwrap());
        }
        let mut after=before.clone();let mut inverses=Vec::new();
        for mutation in &mutations {inverses.push(semio_s_artifact_draw_drawing_mutations::inverse_drawing_mutation(&after,mutation).unwrap());semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,mutation).unwrap();}
        let saved=after.clone();for batch in inverses.into_iter().rev(){for mutation in batch {semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,&mutation).unwrap();}}
        assert_eq!(after,before,"{} undo",row["name"]);for mutation in &mutations {semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,mutation).unwrap();}assert_eq!(after,saved,"{} replay",row["name"]);
    }
}
