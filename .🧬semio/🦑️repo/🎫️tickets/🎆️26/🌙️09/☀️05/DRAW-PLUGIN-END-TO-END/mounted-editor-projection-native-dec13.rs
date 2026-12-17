/** 📐 Publishes funded implicit artboard dimensions for an asset-free Editor. */
#[semio_framework_async_macros::async_test]
async fn mounted_editor_projection_funds_asset_free_artboard() {
    let path = std::env::var("DRAW_ARTBOARD_METERED_CASES").unwrap();
    let cases: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut row = cases["cases"].as_array().unwrap().iter().find(|row| row["name"] == "mixed-positive-max").unwrap().clone();
    row["document"]["layers"].as_array_mut().unwrap().retain(|layer| layer["kind"] != "image");
    row["document"]["assets"] = serde_json::json!({});
    let mut source = source(&row).await;
    let render = render(&source, 881323, 1);
    let read = source.snapshot_read().unwrap();
    assert!(read.get().assets.is_empty());
    let expected = semio_s_artifact_draw_drawing_geometry::resolve_drawing_artboard(read.get()).unwrap();
    assert!(prepare_editor(render, read.get()));
    let (slot, job) = install(render, read);
    let mut worker = factory(job, &input(slot, identity(render), job), None).unwrap();
    worker.caller.renew_each_turn(16, 1 << 24);
    let published = drive(&mut worker);
    let observed = with_visual(Some(render), |plan, _, fresh, raster, artboard| {
        (plan.is_some() && fresh && raster.is_some(), artboard.map(|artboard| artboard.dimensions))
    });
    if !published { worker.cancel(); }
    worker.finish();
    finish(render.app_instance_id, &mut source);
    assert!(published);
    assert_eq!(observed, (true, Some([expected.width, expected.height])));
}
