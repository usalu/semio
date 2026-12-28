/// 🪪️ The authoring identity a browser host drives the guest with: no Work lender of its own, so every hop that needs one
/// has to be lent by the framework route that takes it.
fn host_identity() -> semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'static> {
    use semio_os_kernel::os_vcs::io::binary::entity_identity::control::{EntityIdentityAuthority, Observer};
    let observer: &'static mut Observer<'static> = Box::leak(Box::new(|_: semio_framework_value::native_encoding::NativeEncodeProgress| true));
    EntityIdentityAuthority::new(1usize << 24, observer).expect("host authoring identity admission")
}

/// 🔎️ Probe: a photo is imported through the staged file command and then painted on, with the browser's stock of
/// 2^31 per axis, and the first retained sum a 32-bit guest could not hold stops the run with its operands and caller.
async fn probe_photo_import(side: u32, noise: bool) {
    #[allow(unused_unsafe)]
    unsafe {
        std::env::set_var("SEMIO_WASM32_SUM_PROBE", "1");
    }
    let mut seed = 12345_u32;
    let pixels: Vec<u8> = (0..side * side)
        .flat_map(|index| {
            if !noise {
                return [51, 119, 204, 255];
            }
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345) & 0x7fff_ffff;
            let grain = ((seed >> 16) & 15) as u8;
            let (x, y) = (index % side, index / side);
            [((x * 240 / side) as u8).wrapping_add(grain), ((y * 240 / side) as u8).wrapping_add(grain), 128 + grain * 4, 255]
        })
        .collect();
    let png = semio_framework_pixels::encode_png_rgba8(side, side, &pixels).expect("png");
    let payload = format!("data:image/png;base64,{}", semio_framework_io_base64::base64_standard_encode(&png));
    let mut app = context::app().await;
    let meta = semio_plugin::artifact_app_laws::meta("local");
    let policy = raster_mounted_owner_policy();
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: create_raster_app().id }, command_id: "importPngFile".into() };
    let chunks = semio_framework::kernel::import_payload_chunks(&payload);
    let copied = |app: &mut context::RasterAppFixture| app.1.cx().retained_progress().copied_bytes;
    eprintln!("[probe {side} noise={noise}] png={} payload={} chunks={} copied_at_start={}", png.len(), payload.len(), chunks.len(), copied(&mut app));
    for chunk in chunks {
        let args = semio_framework::kernel::import_chunk_arguments("probe.png", &chunk, None);
        semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0, &address, Some(args), None, &meta, &mut host_identity(), app.1.cx(), policy.close).await.expect("staged PNG command dispatch");
        eprintln!("[probe {side}] chunk {} copied={}", chunk.chunk, copied(&mut app));
    }
    let outcome = semio_plugin::artifact_app_laws::advance_registered_typed_operation_within(&mut app.0, meta.instance_id, policy, &mut host_identity(), app.1.cx(), 1_000_000).await;
    let total = copied(&mut app);
    let turns = outcome.as_ref().map(|(_, turns, _)| *turns).ok();
    eprintln!("[probe-row] side={side} noise={noise} png={} payload={} turns={turns:?} copied={total} per_png_byte={:.1} per_payload_byte={:.1}", png.len(), payload.len(), total as f64 / png.len() as f64, total as f64 / payload.len() as f64);
    if let Ok((receipt, _, _)) = &outcome {
        let mut stages = std::collections::BTreeMap::<(&str, &str), [usize; 4]>::new();
        for turn in &receipt.turn_costs {
            let row = stages.entry((turn.stage, turn.publication_stage)).or_default();
            row[0] += 1;
            row[1] += turn.copied_bytes;
            row[2] += turn.publication_copied_bytes;
            row[3] += turn.maintenance_copied_bytes;
        }
        for ((stage, publication_stage), [count, bytes, publication, maintenance]) in stages {
            eprintln!("[probe-stage] side={side} stage={stage} publication_stage={publication_stage} turns={count} copied={bytes} in_publication={publication} in_maintenance={maintenance}");
        }
    }
    assert!(matches!(outcome, Ok((_, _, true))), "retained PNG publication");
    let current = app.snapshot().expect("the imported document");
    assert_eq!(current.layers.len(), 1, "the photo is a layer");
    let layer = semio_s_artifact_raster_raster_model::layer_node_id(&current.layers[0]).to_owned();
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(current);
    let mut stroke = semio_plugin::artifact_app_laws::meta("local");
    stroke.view_state = Some(context::raster_view_state().into());
    let command = RasterCommand::PaintStroke(semio_s_artifact_raster_raster_editor::commands::paint_stroke::PaintStroke { ps: None, layer_id: layer, tool: "brush".into(), xs: vec![8.5, 16.5, 24.5], ys: vec![8.5, 16.5, 8.5], phase: None, reason: None, press: None });
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &stroke, policy, &mut host_identity(), app.1.cx()).await.expect("stroke dispatch");
    semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut host_identity(), app.1.cx()).await.expect("settle the stroke");
    eprintln!("[probe {side}] stroked copied={}", copied(&mut app));
}

#[semio_framework_async_macros::async_test]
async fn photo_import_probe_flat_512() {
    probe_photo_import(512, false).await;
}

#[semio_framework_async_macros::async_test]
async fn photo_import_probe_noise_100() {
    probe_photo_import(100, true).await;
}

#[semio_framework_async_macros::async_test]
async fn photo_import_probe_noise_250() {
    probe_photo_import(250, true).await;
}

#[semio_framework_async_macros::async_test]
async fn photo_import_probe_noise_500() {
    probe_photo_import(500, true).await;
}

#[semio_framework_async_macros::async_test]
async fn photo_import_probe_noise_1000() {
    probe_photo_import(1000, true).await;
}
