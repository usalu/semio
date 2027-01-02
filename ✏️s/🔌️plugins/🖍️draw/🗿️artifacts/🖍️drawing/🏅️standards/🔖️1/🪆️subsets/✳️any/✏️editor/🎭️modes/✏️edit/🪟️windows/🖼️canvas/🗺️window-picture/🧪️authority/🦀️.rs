//! ♿️ Outline values are keyed by both the authored snapshot and the retained canvas build.
use super::*;
use semio_s_artifact_draw_drawing_model::{create_layer_by_kind, identity::DrawingIdentity, layer_base, layer_base_mut};

#[test]
fn outline_updates_while_a_previous_build_remains_visible() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let build = law["visual"].as_u64().unwrap();
    let changes = (build, None, Vec::new());
    let mut picture = WindowPicture::default();
    let mut state = None;
    for row in law["layers"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let name = row["name"].as_str().unwrap();
        let revision = row["revision"].as_u64().unwrap();
        let mut layer = create_layer_by_kind(DrawingIdentity::admit(id.into()).unwrap(), "path");
        layer_base_mut(&mut layer).name = name.into();
        let document = DrawingSnapshot { layers: vec![layer].into(), ..Default::default() };
        let document_key = SceneIdentity { instance: law["instance"].as_u64().unwrap() as u32, base: revision, generation: 1, revision: [revision as u8; 32] };
        state = Some(PictureState { document: document_key, visual: Some(build), revision: 43, fresh: revision == 8 });
        picture.derive(None, Some(&changes), &document, state);
        assert_eq!(super::super::outline::outline_page(&picture.index, &[], &[]), [id.to_owned()]);
        let outline = picture.memo.outline(state, ["Drawing", "selectDirect"], &[], &[], &[], || DslValue::String(layer_base(document.layers.get(0).unwrap()).name.to_string()));
        assert_eq!(outline, DslValue::String(name.into()));
        assert_eq!(picture.memo.computed, row["recomputed"].as_u64().unwrap());
        assert_eq!(picture.memo.kept_outline(state, ["Drawing", "selectDirect"], &[], &[], &[]), Some(&outline));
        assert!(picture.memo.kept_outline(None, ["Drawing", "selectDirect"], &[], &[], &[]).is_none());
        assert!(picture.memo.kept_outline(state, ["Drawing", "editNodes"], &[], &[], &[]).is_none());
        picture.update(None, Some(changes.clone()), document.layers.len(), &[], &[]).unwrap();
    }
    let option = vec![law["pointOption"].as_str().unwrap().to_owned()];
    let point_row = picture.memo.outline(state, ["Drawing", "selectDirect"], &[], &option, &[], || DslValue::Bool(true));
    let option_row = picture.memo.outline(state, ["Drawing", "selectDirect"], &[], &[], &option, || DslValue::Bool(false));
    assert_eq!(point_row, DslValue::Bool(true));
    assert_eq!(option_row, DslValue::Bool(false));
}

#[test]
fn selection_extents_reuses_only_an_exact_prepared_view_and_selection() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let rows = law["selectionFit"]["cases"].as_array().unwrap();
    let source = SceneIdentity { instance: 9, base: 1, generation: 1, revision: [1;32] };
    let state = PictureState { document: source, visual: Some(43), revision: 1, fresh: true };
    let mut memo = PictureMemo::default();
    let mut computed = 0;
    for (row, key, runs) in [(0,Some(state),1), (0,Some(state),1), (1,Some(state),2),
        (1,Some(PictureState { visual: Some(44), ..state }),3), (2,None,4), (2,None,5)] {
        let row = &rows[row];
        let selection: Vec<String> = serde_json::from_value(row["selection"].clone()).unwrap();
        let expected = (serde_json::from_value(row["handles"].clone()).unwrap(), serde_json::from_value(row["frame"].clone()).unwrap());
        assert_eq!(memo.selection_extents(key, &selection, || { computed += 1; Ok(expected) }).unwrap(), expected);
        assert_eq!(computed, runs);
    }
    let large: Vec<_> = (0..=SELECTION_MEMO_LIMIT).map(|id| id.to_string()).collect();
    for _ in 0..2 {
        memo.selection_extents(Some(state), &large, || { computed += 1; Ok((None, None)) }).unwrap();
    }
    assert_eq!(computed, 7);
}

#[test]
fn text_targets_reuse_authored_identity_and_respect_nested_transforms() {
    fn layer(row: &serde_json::Value) -> DrawingLayerNode {
        let kind = row["kind"].as_str().unwrap();
        let id = row["id"].as_str().unwrap();
        let mut node = create_layer_by_kind(DrawingIdentity::admit(id.to_owned().into()).unwrap(), kind);
        let base = layer_base_mut(&mut node);
        base.visible = row["visible"].as_bool().unwrap_or(true);
        base.locked = row["locked"].as_bool().unwrap_or(false);
        if !row["matrix"].is_null() {
            base.transform = semio_s_artifact_draw_drawing_model::drawing_matrix_to_transform(serde_json::from_value(row["matrix"].clone()).unwrap());
        }
        match &mut node {
            DrawingLayerNode::Group(group) => group.children = row["children"].as_array().unwrap().iter().map(layer).collect::<Vec<_>>().into(),
            DrawingLayerNode::Text(text) => {
                text.content = row["content"].as_str().unwrap().to_owned().into();
                text.x = row["x"].as_f64().unwrap();
                text.y = row["y"].as_f64().unwrap();
                text.size = row["size"].as_f64().unwrap();
            }
            _ => panic!("expected a text target or its containing group"),
        }
        node
    }
    fn verify(boxes: &[[f64;4]], expected: &serde_json::Value) {
        let expected: Vec<[f64;4]> = serde_json::from_value(expected.clone()).unwrap();
        assert_eq!(boxes.len(), expected.len());
        for (box_, expected) in boxes.iter().zip(expected) {
            for (actual, expected) in box_.iter().zip(expected) { assert!((actual - expected).abs() < 1e-8); }
        }
    }

    use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let law = &law["textTargets"];
    let mut inputs = law["layers"].as_array().unwrap().clone();
    let document = |inputs: &[serde_json::Value]| DrawingSnapshot { layers: inputs.iter().map(layer).collect::<Vec<_>>().into(), ..Default::default() };
    let source = SceneIdentity { instance: 9, base: 1, generation: 1, revision: [4;32] };
    let mut memo = PictureMemo::default();
    let first = document(&inputs);
    let first_targets = memo.text_targets(Some(source), &first);
    verify(first_targets, &law["first"]);
    let address = first_targets.as_ptr();
    assert_eq!(memo.text_targets(Some(source), &first).as_ptr(), address);

    let changed = law["changed"]["id"].as_str().unwrap();
    let children = inputs[1]["children"].as_array_mut().unwrap();
    children.iter_mut().find(|row| row["id"] == changed).unwrap()["content"] = law["changed"]["content"].clone();
    let later = document(&inputs);
    let next = SceneIdentity { revision: [5;32], ..source };
    verify(memo.text_targets(Some(next), &later), &law["after"]);
    verify(memo.text_targets(None, &first), &law["first"]);
}

#[test]
fn artboard_reuses_the_corner_and_replaces_it_when_an_extreme_root_shrinks() {
    use semio_s_artifact_draw_drawing_model::{DrawingArtboard, DrawingLayerNode, PathSegment};
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut picture = WindowPicture::default();
    let mut basis = None;
    for row in law["viewportMemo"]["frames"].as_array().unwrap() {
        let build = row["build"].as_u64().unwrap();
        let layers = row["roots"].as_array().unwrap().iter().enumerate().map(|(index, bounds)| {
            let [width, height]: [f64; 2] = serde_json::from_value(bounds.clone()).unwrap();
            let id = DrawingIdentity::admit(format!("root-{index}").into()).unwrap();
            let mut layer = create_layer_by_kind(id, "path");
            let DrawingLayerNode::Path(path) = &mut layer else { unreachable!() };
            path.segments = vec![PathSegment::Move { to: [0.0,0.0] }, PathSegment::Line { to: [width,height] }].into();
            layer
        }).collect::<Vec<_>>().into();
        let artboard: Option<[f64; 2]> = serde_json::from_value(row["artboard"].clone()).unwrap();
        let document = DrawingSnapshot {
            layers,
            artboard: artboard.map(|[width,height]| DrawingArtboard { width,height }),
            ..Default::default()
        };
        let state = Some(PictureState { document: SceneIdentity { instance: 9, base: build, generation: 1, revision: [build as u8;32] },
            visual: Some(build), revision: build as u32, fresh: true });
        let changes = (build, basis, serde_json::from_value(row["dirty"].clone()).unwrap());
        picture.derive(None, Some(&changes), &document, state);
        let expected: [f64; 2] = serde_json::from_value(row["expected"].clone()).unwrap();
        assert_eq!(picture.artboard(&document), expected);
        assert_eq!(picture.measured, row["measured"].as_u64().unwrap());
        picture.update(None, Some(changes), document.layers.len(), &[], &[]).unwrap();
        basis = Some(build);
    }
}

#[test]
fn implicit_artboard_respects_nested_transforms_and_replaces_extreme_roots() {
    use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, PathSegment, drawing_matrix_to_transform};
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let law = &law["transformedExtent"];
    let node = |id: &str, kind: &str, matrix: Option<&str>| {
        let mut layer = create_layer_by_kind(DrawingIdentity::admit(id.to_owned().into()).unwrap(), kind);
        if let Some(matrix) = matrix {
            layer_base_mut(&mut layer).transform = drawing_matrix_to_transform(serde_json::from_value(law[matrix].clone()).unwrap());
        }
        layer
    };
    let mut path = node("shape", "path", None);
    let mut inner = node("inner", "group", Some("inner"));
    let mut outer = node("outer", "group", Some("outer"));
    let [x, y, width, height]: [f64; 4] = serde_json::from_value(law["path"].clone()).unwrap();
    let DrawingLayerNode::Path(shape) = &mut path else { unreachable!() };
    shape.segments = vec![
        PathSegment::Move { to: [x,y] }, PathSegment::Line { to: [x+width,y] },
        PathSegment::Line { to: [x+width,y+height] }, PathSegment::Line { to: [x,y+height] },
        PathSegment::Close,
    ].into();
    let DrawingLayerNode::Group(group) = &mut inner else { unreachable!() };
    group.children = vec![path].into();
    let DrawingLayerNode::Group(group) = &mut outer else { unreachable!() };
    group.children = vec![inner].into();
    let document = DrawingSnapshot { layers: vec![outer].into(), ..Default::default() };
    let mut picture = WindowPicture::default();
    picture.derive(None, None, &document, None);
    let expected: [f64; 2] = serde_json::from_value(law["expected"].clone()).unwrap();
    for (actual, expected) in picture.artboard(&document).into_iter().zip(expected) {
        assert!((actual - expected).abs() < 1e-8);
    }

    let roots = law["rootCount"].as_u64().unwrap() as usize;
    let mut corners = vec![[0.0; 2]; roots];
    for entry in law["initial"].as_array().unwrap() {
        let values = entry.as_array().unwrap();
        corners[values[0].as_u64().unwrap() as usize] = [values[1].as_f64().unwrap(), values[2].as_f64().unwrap()];
    }
    let mut extents = RootExtents::measure(roots, |index| corners[index]);
    assert_eq!(extents.corner(), [1500.0,1200.0]);
    for row in law["updates"].as_array().unwrap() {
        let slot = row["slot"].as_u64().unwrap() as usize;
        extents.replace(slot, serde_json::from_value(row["corner"].clone()).unwrap());
        let maximum: [f64; 2] = serde_json::from_value(row["maximum"].clone()).unwrap();
        assert_eq!(extents.corner(), maximum);
    }
}
