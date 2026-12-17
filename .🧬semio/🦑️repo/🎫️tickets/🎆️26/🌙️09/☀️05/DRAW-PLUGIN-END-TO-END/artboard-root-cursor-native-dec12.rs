/** 🧪 Pays for an actual snapshot root and refuses foreign source authority. */
#[semio_framework_async_macros::async_test]
async fn artboard_root_cursor_matches_neutral_image_fixture() {
    use crate::artboard_root::{ArtboardRoot, ArtboardRootCursor};
    use semio_framework_job::OriginalRetirementPump;
    use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
    let path = std::env::var("DRAW_ARTBOARD_ROOT_CASES").unwrap();
    let case: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let row = rows().into_iter().find(|row| row["name"] == case["fixture"]).unwrap();
    let mut source = source(&row).await;
    let generation = source.generation();
    let canonical = source.content_revision();
    let read = source.snapshot_read().unwrap();
    let pump = OriginalRetirementPump::new();
    let mut turn = pump.turn(4_000_000, u64::MAX, || Some(0), TEST_GRANT).unwrap();
    let ((cursor, progress), _) = turn.with_effect(|effect| {
        let mut denied = effect.nested_within(TEST_GRANT, 0);
        let (none, progress) = ArtboardRootCursor::new(&read, generation, canonical, &mut denied).unwrap();
        assert!(none.is_none());
        assert_eq!(progress, Default::default());
        assert_eq!(denied.performed_work(), 0);
        let mut funded = effect.nested_within(TEST_GRANT, case["workBudget"].as_u64().unwrap());
        ArtboardRootCursor::new(&read, generation, canonical, &mut funded).unwrap()
    }).unwrap().unwrap();
    assert!(progress.fits(TEST_GRANT));
    let cursor = cursor.unwrap();
    let (stale, _) = turn.with_effect(|effect| ArtboardRootCursor::new(&read, generation + 1, canonical, effect).is_err()).unwrap().unwrap();
    assert!(stale);
    let (observed, charged) = turn.with_effect(|effect| {
        let mut limited = effect.nested_within(TEST_GRANT, 1);
        assert!(matches!(cursor.root(&read, 0, &mut limited).unwrap(), ArtboardRoot::Pending));
        let mut funded = effect.nested_within(TEST_GRANT, case["workBudget"].as_u64().unwrap());
        let ArtboardRoot::Found(node) = cursor.root(&read, case["index"].as_u64().unwrap() as usize, &mut funded).unwrap() else { panic!("expected image root") };
        let DrawingLayerNode::Image(image) = node else { panic!("expected image") };
        let observed = (semio_s_artifact_draw_drawing_model::layer_base(node).id.to_string(), image.width, image.height);
        assert!(funded.performed_work() > 0);
        observed
    }).unwrap().unwrap();
    assert!(charged > 0);
    println!("root source quote {}, charged Work {}", read.get().layers.get_source_work_demand(0).unwrap(), charged);
    assert_eq!(observed, (case["id"].as_str().unwrap().to_string(), case["width"].as_f64().unwrap(), case["height"].as_f64().unwrap()));
    let (end, _) = turn.with_effect(|effect| matches!(cursor.root(&read, 1, effect).unwrap(), ArtboardRoot::End)).unwrap().unwrap();
    assert!(end);
    let other = OriginalRetirementPump::new();
    let mut foreign = other.turn(4_000_000, u64::MAX, || Some(0), TEST_GRANT).unwrap();
    let (refused, _) = foreign.with_effect(|effect| cursor.root(&read, 0, effect).is_err()).unwrap().unwrap();
    assert!(refused);
    drop(read);
    finish(790030, &mut source);
}

/** 📐 Compares funded root extents with the neutral image and rectangle case. */
#[semio_framework_async_macros::async_test]
async fn artboard_simple_extent_matches_independent_case() {
    use crate::artboard_root::{ArtboardRootCursor, SimpleExtent};
    use semio_framework_job::OriginalRetirementPump;
    let path = std::env::var("DRAW_ARTBOARD_SIMPLE_CASES").unwrap();
    let case: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let row = serde_json::json!({"document": case["document"]});
    let mut source = source(&row).await;
    let read = source.snapshot_read().unwrap();
    let pump = OriginalRetirementPump::new();
    let mut turn = pump.turn(4_000_000, u64::MAX, || Some(0), TEST_GRANT).unwrap();
    let (mut owner, _) = turn.with_effect(|effect| {
        let (mut cursor, _) = ArtboardRootCursor::new(&read, source.generation(), source.content_revision(), effect).unwrap();
        SimpleExtent::new(&mut cursor, effect).unwrap().0.unwrap()
    }).unwrap().unwrap();
    for _ in 0..10 {
        let (progress, charged) = turn.with_effect(|effect| {
            let mut funded = effect.nested_within(TEST_GRANT, 16);
            owner.step(&read, &mut funded).unwrap()
        }).unwrap().unwrap();
        assert!(charged <= 16 && progress.fits(TEST_GRANT));
        if owner.dimensions().is_some() { break; }
    }
    assert_eq!(owner.dimensions(), Some([case["expected"][0].as_f64().unwrap(), case["expected"][1].as_f64().unwrap()]));
    drop(read);
    finish(790031, &mut source);
}
