/// 🧮️ A photo import settles in few turns: one turn runs many worker steps, not one item budget's worth.
#[semio_framework_async_macros::async_test]
async fn a_photo_import_settles_within_its_turn_bound() {
    use semio_os_kernel::os_vcs::io::binary::entity_identity::control::{EntityIdentityAuthority, Observer};
    let law: serde_json::Value = serde_json::from_str(include_str!("fixture.json")).unwrap();
    let side = law["side"].as_u64().unwrap() as u32;
    let mut seed = 12345_u32;
    let pixels: Vec<u8> = (0..side * side)
        .flat_map(|index| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345) & 0x7fff_ffff;
            let grain = ((seed >> 16) & 15) as u8;
            [((index % side) as u8).wrapping_add(grain), ((index / side) as u8).wrapping_add(grain), 128 + grain * 4, 255]
        })
        .collect();
    let png = semio_framework_pixels::encode_png_rgba8(side, side, &pixels).expect("png");
    let payload = format!("data:image/png;base64,{}", semio_framework_io_base64::base64_standard_encode(&png));
    let observer: &'static mut Observer<'static> = Box::leak(Box::new(|_: semio_framework_value::native_encoding::NativeEncodeProgress| true));
    let mut identity = EntityIdentityAuthority::new(1usize << 24, observer).expect("host authoring identity admission");
    let mut app = context::app().await;
    let meta = semio_plugin::artifact_app_laws::meta("local");
    let policy = raster_mounted_owner_policy();
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: create_raster_app().id }, command_id: "importPngFile".into() };
    for chunk in semio_framework::kernel::import_payload_chunks(&payload) {
        let args = semio_framework::kernel::import_chunk_arguments("probe.png", &chunk, None);
        semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0, &address, Some(args), None, &meta, &mut identity, app.1.cx(), policy.close).await.expect("staged PNG command dispatch");
    }
    let _turns = semio_plugin::artifact_app_laws::arm_host_worker_turns();
    let maximum = law["maximumTurns"].as_u64().unwrap() as usize;
    semio_plugin::artifact_app_laws::settle_registered_typed_operation_within(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx(), maximum).await.expect("the import settles within its turn bound");
    let current = app.snapshot().expect("the imported document");
    assert_eq!(current.layers.len(), 1, "the photo is a layer");
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(current);
}

/// 🛑️ A cancel between browser-sized turns ends the import without a layer.
#[semio_framework_async_macros::async_test]
async fn a_photo_import_cancelled_between_long_turns_publishes_nothing() {
    use semio_os_kernel::os_vcs::io::binary::entity_identity::control::{EntityIdentityAuthority, Observer};
    let law: serde_json::Value = serde_json::from_str(include_str!("fixture.json")).unwrap();
    let side = law["side"].as_u64().unwrap() as u32;
    let mut seed = 12345_u32;
    let pixels: Vec<u8> = (0..side * side)
        .flat_map(|index| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345) & 0x7fff_ffff;
            let grain = ((seed >> 16) & 15) as u8;
            [((index % side) as u8).wrapping_add(grain), ((index / side) as u8).wrapping_add(grain), 128 + grain * 4, 255]
        })
        .collect();
    let png = semio_framework_pixels::encode_png_rgba8(side, side, &pixels).expect("png");
    let payload = format!("data:image/png;base64,{}", semio_framework_io_base64::base64_standard_encode(&png));
    let observer: &'static mut Observer<'static> = Box::leak(Box::new(|_: semio_framework_value::native_encoding::NativeEncodeProgress| true));
    let mut identity = EntityIdentityAuthority::new(1usize << 24, observer).expect("host authoring identity admission");
    let mut app = context::app().await;
    let meta = semio_plugin::artifact_app_laws::meta("local");
    let policy = raster_mounted_owner_policy();
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: create_raster_app().id }, command_id: "importPngFile".into() };
    let mut admitted = None;
    for chunk in semio_framework::kernel::import_payload_chunks(&payload) {
        let args = semio_framework::kernel::import_chunk_arguments("probe.png", &chunk, None);
        let response = semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0, &address, Some(args), None, &meta, &mut identity, app.1.cx(), policy.close).await.expect("staged PNG command dispatch");
        if let (Some(operation), Some(generation)) = (response.output.get("operationId").and_then(|value| value.as_str()), response.output.get("generation").and_then(|value| value.as_str())) {
            admitted = Some((operation.parse::<u64>().expect("operation id"), generation.parse::<u64>().expect("generation")));
        }
    }
    let _turns = semio_plugin::artifact_app_laws::arm_host_worker_turns();
    let (_, _, complete) = semio_plugin::artifact_app_laws::advance_registered_typed_operation_within(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx(), law["turnsBeforeCancel"].as_u64().unwrap() as usize).await.expect("funded import turn");
    assert!(!complete, "one turn's item bound cannot finish this image");
    let (operation, generation) = admitted.expect("the final PNG chunk admits an operation");
    let args = semio_framework_value::DslValue::Object(vec![("operationId".into(), semio_framework_value::DslValue::String(format!("{operation:016x}"))), ("generation".into(), semio_framework_value::DslValue::String(format!("{generation:016x}")))]);
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "cancelTypedOperation", Some(args), &meta, &mut identity, app.1.cx(), policy.close).await.expect("exact import cancellation");
    let (_, _, complete) = semio_plugin::artifact_app_laws::advance_registered_typed_operation_within(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx(), 100_000).await.expect("funded cancellation retirement");
    assert!(complete, "the cancelled import retires");
    let current = app.snapshot().expect("the unchanged document");
    assert!(current.layers.is_empty(), "a cancelled import publishes no layer");
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(current);
}
