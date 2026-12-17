/** 🧪 Preserves the peer artboard comparison and refusal at the structural depth limit. */
#[semio_framework_async_macros::async_test]
async fn artboard_metered_peer_geometry_and_depth_controls() {
    use crate::artboard_work::ArtboardWork;
    use semio_framework_job::OriginalRetirementPump;
    use semio_s_artifact_draw_drawing_model::{
        DrawingLayerNode, DrawingRect, create_drawing_group_layer, create_drawing_shape_layer_rect,
        create_drawing_text_layer, identity::DrawingIdentity,
    };
    let id = |value: &str| DrawingIdentity::admit(value.to_string().into()).unwrap();
    for depth in [1, 31, 32] {
        let mut document = DrawingSnapshot::default();
        document.artboard = None;
        let mut rect = create_drawing_shape_layer_rect(id("rect"), "rect");
        if let DrawingLayerNode::Shape(shape) = &mut rect {
            shape.rect = Some(DrawingRect {x: 4.0, y: 7.0, width: 20.0, height: 30.0});
        }
        let mut text = create_drawing_text_layer(id("text"), "text");
        if let DrawingLayerNode::Text(body) = &mut text {
            body.content = "ä\r\nabc\rx".into();
            body.x = 2.0;
            body.y = 3.0;
        }
        let mut leaf = rect;
        let mut text = Some(text);
        for index in 0..depth {
            let mut group = create_drawing_group_layer(id(&format!("group{index}")), "group");
            let DrawingLayerNode::Group(body) = &mut group else { unreachable!() };
            body.children.push(leaf);
            if index == 0 { body.children.push(text.take().unwrap()); }
            leaf = group;
        }
        document.layers.push(leaf);
        let expected = (depth < 32).then(|| semio_s_artifact_draw_drawing_geometry::resolve_drawing_artboard(&document).unwrap());
        let registry = semio_framework_value_snapshot_read::SnapshotReadRegistryHandle::new();
        let held = std::sync::Arc::new(document);
        let lease = registry.try_issue(held.clone()).ok().unwrap();
        let read = semio_framework_value_snapshot_read::SnapshotRead::new(held.clone(), lease);
        let pump = OriginalRetirementPump::new();
        let mut turn = pump.turn(4_000_000, u64::MAX, || Some(0), TEST_GRANT).unwrap();
        let (mut owner, _) = turn.with_effect(|effect| {
            assert!(effect.performed(1).unwrap());
            ArtboardWork::new(read, effect.work_source_turn().unwrap().issuer())
        }).unwrap().unwrap();
        let (denied, work) = turn.with_effect(|effect| {
            let mut denied = effect.nested_within(Default::default(), 0);
            owner.step(&mut denied).unwrap()
        }).unwrap().unwrap();
        assert_eq!(denied, Default::default());
        assert_eq!(work, 0);
        assert!(!owner.done());
        let mut failure = None;
        let mut turns = 0;
        for _ in 0..1000 {
            let (result, work) = turn.with_effect(|effect| {
                let mut granted = effect.nested_within(TEST_GRANT, 16);
                owner.step(&mut granted)
            }).unwrap().unwrap();
            assert!((1..=16).contains(&work));
            turns += 1;
            if let Err(error) = result { failure = Some(error.to_string()); break; }
            if owner.done() { break; }
        }
        let dimensions = owner.dimensions();
        drop(owner.take_test_read());
        assert!(registry.terminal_is_empty());
        let expected = expected.map(|value| [value.width, value.height]);
        assert_eq!(dimensions, expected, "depth {depth} after {turns} turns");
        if depth == 32 {
            assert!(failure.is_some_and(|reason| reason.contains("drawing.viewer.artboard-depth")));
        } else {
            assert!(failure.is_none());
        }
    }
}
