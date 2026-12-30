use super::*;

fn photo(fixture: &serde_json::Value) -> (DrawingSnapshot, String) {
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    let identity = semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit("Photo".to_string().into()).expect("a fixture identity");
    let mut base = semio_s_artifact_draw_drawing_model::default_layer_base(identity, "Photo");
    base.transform.x = number(&fixture["frame"]["x"]);
    base.transform.y = number(&fixture["frame"]["y"]);
    let layer = DrawingLayerNode::Image(semio_s_artifact_draw_drawing_model::DrawingImageBody { base, image_key: "photo".into(), width: number(&fixture["frame"]["width"]), height: number(&fixture["frame"]["height"]), crop: None });
    let id = layer_id(&layer).to_string();
    let mut document = DrawingSnapshot { layers: vec![layer].into(), ..Default::default() };
    let [width, height]: [u32; 2] = serde_json::from_value(fixture["asset"].clone()).unwrap();
    document.assets.insert(PagedUtf8::from("photo"), semio_s_artifact_draw_drawing_model::picture_pixels::picture_of(width,height,vec![[0, 0, 0, 255]; (width * height) as usize]).unwrap());
    (document, id)
}

fn cropping(fixture: &serde_json::Value) -> (DrawingSnapshot, DrawingSession) {
    let (document, id) = photo(fixture);
    let mut session = admitted_session("selectDirect", "");
    session.window_config.viewport = store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 };
    session.interaction.ids = vec![id];
    session.finish_draft_or_edit_text(base(&document)).unwrap();
    assert!(session.tool.matches("cropping"));
    (document, session)
}

#[test]
fn canvas_crop_drags_stay_ephemeral_and_commit_one_edit() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/✂️crop-canvas/🔣️.json")).unwrap();
    let (document, mut session) = cropping(&fixture);
    for drag in fixture["drags"].as_array().unwrap() {
        let [from, to]: [[f64; 2]; 2] = [serde_json::from_value(drag["from"].clone()).unwrap(), serde_json::from_value(drag["to"].clone()).unwrap()];
        assert!(session.press(pointer("selectDirect", from)).unwrap().artifact_mutations.is_empty());
        assert!(session.sample(to, false, false).unwrap().artifact_mutations.is_empty());
        assert!(session.release("canvasPointerUp", pointer("selectDirect", to), base(&document)).unwrap().unwrap().artifact_mutations.is_empty());
        let preview = session.preview().crop.expect("the crop stays open between drags");
        assert_eq!(preview.crop, Some(serde_json::from_value(drag["crop"].clone()).unwrap()), "{}", drag["name"]);
        assert_eq!(preview.size, serde_json::from_value::<[f64; 2]>(drag["size"].clone()).unwrap(), "{}", drag["name"]);
    }
    let emit = session.finish_draft_or_edit_text(base(&document)).unwrap();
    assert!(session.tool.at_rest());
    let committed = &fixture["committed"];
    let [DrawingMutation::UpdateImage(image), DrawingMutation::UpdateLayerTransform(place)] = emit.artifact_mutations.as_slice() else { panic!("one image and one placement edit") };
    assert_eq!(image.crop.map(|crop| crop.rectangle()), Some(serde_json::from_value(committed["crop"].clone()).unwrap()));
    assert_eq!([image.width, image.height], [committed["width"].as_f64().unwrap(), committed["height"].as_f64().unwrap()]);
    assert_eq!([place.transform.x, place.transform.y], [committed["x"].as_f64().unwrap(), committed["y"].as_f64().unwrap()]);
}

#[test]
fn escape_and_an_untouched_crop_publish_nothing() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/✂️crop-canvas/🔣️.json")).unwrap();
    let (document, mut session) = cropping(&fixture);
    session.press(pointer("selectDirect", [110.0, 45.0])).unwrap();
    session.sample([85.0, 45.0], false, false).unwrap();
    assert!(session.escape().unwrap().artifact_mutations.is_empty());
    assert!(session.tool.at_rest() && session.preview().crop.is_none());
    let (_, mut untouched) = cropping(&fixture);
    assert!(untouched.press(pointer("selectDirect", [500.0, 500.0])).unwrap().artifact_mutations.is_empty());
    assert!(untouched.tool.at_rest(), "a press outside the frame finishes the crop");
    assert_eq!(document.layers.len(), 1);
}

#[test]
fn capture_loss_rolls_back_only_the_current_crop_drag() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/✂️crop-canvas/🔣️.json")).unwrap();
    let (document, mut session) = cropping(&fixture);
    let case = &fixture["captureLoss"];
    let drags = fixture["drags"].as_array().unwrap();
    for drag in drags.iter().take(case["completedDrags"].as_u64().unwrap() as usize) {
        let from = serde_json::from_value(drag["from"].clone()).unwrap();
        let to = serde_json::from_value(drag["to"].clone()).unwrap();
        session.press(pointer("selectDirect", from)).unwrap();
        session.sample(to, false, false).unwrap();
        session.release("canvasPointerUp", pointer("selectDirect", to), base(&document)).unwrap();
    }
    let before = session.preview().crop.unwrap();
    let drag = &drags[case["drag"].as_u64().unwrap() as usize];
    let from = serde_json::from_value(drag["from"].clone()).unwrap();
    let to = serde_json::from_value(drag["to"].clone()).unwrap();
    session.press(pointer("selectDirect", from)).unwrap();
    session.sample(to, false, false).unwrap();
    assert_ne!(session.preview().crop.as_ref(), Some(&before));
    assert!(session.cancel().artifact_mutations.is_empty());
    assert_eq!(session.preview().crop.as_ref(), Some(&before));
    session.sample(to, false, false).unwrap();
    assert_eq!(session.preview().crop.as_ref(), Some(&before));
    session.press(pointer("selectDirect", from)).unwrap();
    session.sample(to, false, false).unwrap();
    assert!(session.release("canvasPointerUp", pointer("selectDirect", to), base(&document)).unwrap().unwrap().artifact_mutations.is_empty());
    let preview = session.preview().crop.unwrap();
    assert_eq!(preview.crop, Some(serde_json::from_value(drag["crop"].clone()).unwrap()));
    assert_eq!(preview.size, serde_json::from_value::<[f64; 2]>(drag["size"].clone()).unwrap());
    assert!(session.cancel().artifact_mutations.is_empty());
    assert_eq!(session.preview().crop.as_ref(), Some(&preview));
    let outside = serde_json::from_value(case["outside"].clone()).unwrap();
    let emit = session.press(pointer("selectDirect", outside)).unwrap();
    let [DrawingMutation::UpdateImage(image), DrawingMutation::UpdateLayerTransform(place)] = emit.artifact_mutations.as_slice() else { panic!("one image and one placement edit") };
    let committed = &fixture["committed"];
    assert_eq!(image.crop.map(|crop| crop.rectangle()), Some(serde_json::from_value(committed["crop"].clone()).unwrap()));
    assert_eq!([image.width, image.height], [committed["width"].as_f64().unwrap(), committed["height"].as_f64().unwrap()]);
    assert_eq!([place.transform.x, place.transform.y], [committed["x"].as_f64().unwrap(), committed["y"].as_f64().unwrap()]);
    assert!(session.tool.at_rest());
}
