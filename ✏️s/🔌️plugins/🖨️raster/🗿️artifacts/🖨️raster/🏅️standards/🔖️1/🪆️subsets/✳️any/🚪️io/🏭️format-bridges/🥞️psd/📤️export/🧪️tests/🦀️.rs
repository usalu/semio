use super::*;

#[path = "raw-plane-work.rs"]
mod raw_plane_work;

#[test]
fn projection_keeps_editable_planes_and_codec_round_trip() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("projection.json")).unwrap();
    let rgba: Vec<u8> = serde_json::from_value(fixture["rgba"].clone()).unwrap();
    let image = SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), width: 2, height: 1, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8: rgba }], icc: None, metadata: Vec::new() };
    let mut snapshot = raster_document_from_semio_image(image, "fixture", "Fixture").unwrap();
    let raw = raster_psd_composite_preflight(&snapshot, PsdCompression::Raw).unwrap();
    assert_eq!(raw.exact_bytes, fixture["compositeExtents"]["raw"].as_u64());
    assert_eq!(raster_psd_composite_preflight(&snapshot, PsdCompression::Rle).unwrap().maximum_bytes, fixture["compositeExtents"]["rleMaximum"].as_u64());
    assert_eq!(raster_psd_composite_preflight(&snapshot, PsdCompression::Zip).unwrap().maximum_bytes, fixture["compositeExtents"]["zipMaximum"].as_u64());
    if let RasterLayerNode::Pixel { alpha_locked, locked, .. } = &mut snapshot.layers[0] { *alpha_locked = true; *locked = true; }
    let mut upper = snapshot.layers[0].clone();
    if let RasterLayerNode::Pixel { id, name, visible, alpha_locked, locked, .. } = &mut upper { *id = "upper".into(); *name = "Oben 漢字".into(); *visible = false; *alpha_locked = false; *locked = false; }
    snapshot.layers.push(upper);
    let result = decoded_psd_from_raster_snapshot(&snapshot, &mut || Ok(())).unwrap();
    let mut plan = semio_s_artifact_stdio_psd::PsdCompositeExtentPlan::new(&result.document, PsdCompression::Raw).unwrap();
    plan.advance(4).unwrap();
    assert_eq!(plan.extent(), Some(raw));
    assert!(result.losses.iter().any(|loss| matches!(loss, RasterPsdExportLoss::LayerLock(_))));
    let layer = &result.document.layers[0];
    assert_eq!(layer.name, fixture["name"].as_str().unwrap());
    assert_eq!(layer.flags & 1, 1);
    assert_eq!(result.document.layers[1].name, "Oben 漢字");
    assert!(!result.document.layers[1].visible());
    assert_eq!(result.document.layers[1].flags & 1, 0);
    assert_eq!([layer.rect.top, layer.rect.left, layer.rect.bottom, layer.rect.right], [0, 0, 1, 2]);
    for (index, id) in [0, 1, 2, -1].into_iter().enumerate() {
        let expected: Vec<u8> = serde_json::from_value(fixture["planes"][index].clone()).unwrap();
        assert_eq!(layer.plane(id).unwrap(), expected);
    }
    let bytes = semio_s_artifact_stdio_psd::encode_psd(&result.document, Default::default(), &mut |_| true).unwrap();
    let mut cursor = RasterPsdRawRecordCursor::new(&snapshot).unwrap();
    let mut buffer = Vec::with_capacity(4096);
    assert!(cursor.next_record(&snapshot, &mut buffer, 0).is_err());
    let mut records = Vec::new();
    let mut planes = Vec::new();
    for index in 0..snapshot.layers.len() {
        let record = cursor.next_record(&snapshot, &mut buffer, 4096).unwrap().unwrap();
        assert_eq!(record.layer_path(), Some([index as u8].as_slice()));
        records.extend_from_slice(&buffer);
        let mut expected = Vec::new();
        for channel in record.channels() {
            let plane = result.document.layers[index].plane(channel.channel_id).unwrap();
            assert_eq!(channel.channel_bytes, 2 + plane.len() as u64);
            expected.extend_from_slice(&[0, 0]);
            expected.extend_from_slice(plane);
        }
        let mut stream = RasterPsdRawChannelCursor::default();
        let mut layer = Vec::new();
        let grant = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance;
        loop {
            let mut chunk = [0x55; 3];
            let mut turn = semio_framework_job::OriginalRetirementPump::new().turn(4096, u64::MAX, semio_framework_job::default_now_us, grant).unwrap();
            let step = turn.with_effect(|effect| stream.advance(&snapshot, &record, &mut chunk, effect)).unwrap().unwrap().0.result.unwrap().unwrap();
            assert_eq!(step.progress.copied_bytes, step.written);
            assert!(chunk[step.written..].iter().all(|byte| *byte == 0x55));
            layer.extend_from_slice(&chunk[..step.written]);
            if step.done { break; }
        }
        assert_eq!(layer, expected);
        planes.extend_from_slice(&layer);
    }
    assert!(cursor.next_record(&snapshot, &mut buffer, 4096).unwrap().is_none());
    let frames = cursor.frames(&snapshot).unwrap().unwrap();
    let mut reconstructed = frames.prefix().to_vec();
    reconstructed.extend_from_slice(&records);
    reconstructed.extend_from_slice(&planes);
    reconstructed.extend_from_slice(frames.before_composite());
    for plane in &result.document.composite { reconstructed.extend_from_slice(plane); }
    let raw = semio_s_artifact_stdio_psd::PsdEncodeOptions { layers: PsdCompression::Raw, composite: PsdCompression::Raw };
    assert_eq!(reconstructed, semio_s_artifact_stdio_psd::encode_psd(&result.document, raw, &mut |_| true).unwrap());
    assert_eq!(reconstructed.len() as u64, frames.total_bytes);
    let rgba = (0..2).flat_map(|x| result.document.composite.iter().map(move |plane| plane[x])).collect::<Vec<_>>();
    let merged_pages = rgba.chunks(4).map(<[u8]>::to_vec).collect::<Vec<_>>();
    let merged_frame = PsdMergedFrame { width: 2, height: 1, pages: &merged_pages, page_bytes: 4 };
    let mut streamed = Vec::new();
    let mut scratch = Vec::with_capacity(RASTER_PSD_RECORD_BUFFER_BYTES);
    let mut stream = RasterPsdRawStream::new(&snapshot, frames.total_bytes).unwrap();
    let short = semio_framework_job::RetainedCloneGrant { maximum_copy_bytes: 3, ..semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance };
    for _ in 0..512 {
        if stream.done() { break; }
        let mut output = [0x55; 6];
        let mut turn = semio_framework_job::OriginalRetirementPump::new().turn(32_768, u64::MAX, semio_framework_job::default_now_us, short).unwrap();
        let step = turn.with_effect(|effect| stream.advance(&snapshot, Some(&merged_frame), &mut scratch, &mut output, effect))
            .unwrap().unwrap().0.result.unwrap().unwrap();
        assert!(step.written <= 3);
        assert!(output[step.written..].iter().all(|byte| *byte == 0x55));
        streamed.extend_from_slice(&output[..step.written]);
    }
    assert!(stream.done());
    assert_eq!(streamed, reconstructed);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
    let (decoded, _) = semio_s_artifact_stdio_psd::decode_psd(&bytes, Default::default(), &mut |_| true).unwrap();
    assert_eq!(decoded.layers[0].planes, result.document.layers[0].planes);
    assert_eq!(decoded.layers[0].flags & 1, 1);
    assert_eq!(decoded.layers[1].name, "Oben 漢字");
    assert!(!decoded.layers[1].visible());
    assert_eq!(decoded.composite, result.document.composite);
    let imported = super::super::raster_snapshot_from_decoded_psd(&decoded, &mut || Ok(())).unwrap();
    match &imported.snapshot.layers[0] {
        RasterLayerNode::Pixel { alpha_locked, locked, .. } => { assert!(*alpha_locked); assert!(!*locked); }
        _ => panic!("import must keep the layer editable"),
    }
    let again = decoded_psd_from_raster_snapshot(&imported.snapshot, &mut || Ok(())).unwrap();
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(imported.snapshot);
    assert_eq!(again.document.composite, result.document.composite);
    for (a, b) in again.document.layers.iter().zip(&result.document.layers) {
        assert_eq!((&a.name, a.rect, &a.planes), (&b.name, b.rect, &b.planes));
        assert_eq!(a.flags & 3, b.flags & 3);
    }
    assert_eq!(again.document.layers.len(), result.document.layers.len());
}

#[test]
fn refuses_unsupported_edits_and_cancellation() {
    let image = SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), width: 1, height: 1, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8: vec![1, 2, 3, 255] }], icc: None, metadata: Vec::new() };
    let mut snapshot = raster_document_from_semio_image(image, "fixture", "Fixture").unwrap();
    assert!(decoded_psd_from_raster_snapshot(&snapshot, &mut || Err("cancelled".into())).is_err());
    if let RasterLayerNode::Pixel { transform, .. } = &mut snapshot.layers[0] { transform.a = 2.0; }
    assert!(decoded_psd_from_raster_snapshot(&snapshot, &mut || Ok(())).is_err());
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
}

#[test]
fn group_survives_the_psd_codec_and_raster_import() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("projection.json")).unwrap();
    let rgba8 = serde_json::from_value(fixture["rgba"].clone()).unwrap();
    let image = SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), width: 2, height: 1, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8 }], icc: None, metadata: Vec::new() };
    let mut snapshot = raster_document_from_semio_image(image, "group-fixture", "Fixture").unwrap();
    let child = snapshot.layers.pop().unwrap();
    snapshot.layers.push(RasterLayerNode::Group { id: "group".into(), name: fixture["groupName"].as_str().unwrap().into(), visible: true, locked: false, clipping: false, opacity: f32::from(51_u8)/255.0, blend_mode: Default::default(), transform: Default::default(), mask: None, children: vec![child], style: None });
    let projected = decoded_psd_from_raster_snapshot(&snapshot, &mut || Ok(())).unwrap();
    if let RasterLayerNode::Group { transform, .. } = &mut snapshot.layers[0] { transform.x = 1.0; }
    assert!(matches!(decoded_psd_from_raster_snapshot(&snapshot, &mut || Ok(())), Err(RasterPsdExportError::Unsupported("group properties"))));
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
    assert_eq!(projected.document.layers[0].opacity,51);
    assert_eq!(projected.document.layers[0].group.as_ref().unwrap().children[0].name, "Fixture");
    let bytes = semio_s_artifact_stdio_psd::encode_psd(&projected.document, Default::default(), &mut |_| true).unwrap();
    let (decoded, _) = semio_s_artifact_stdio_psd::decode_psd(&bytes, Default::default(), &mut |_| true).unwrap();
    let imported = super::super::raster_snapshot_from_decoded_psd(&decoded, &mut || Ok(())).unwrap();
    match &imported.snapshot.layers[0] {
        RasterLayerNode::Group { name, children, opacity, .. } => { assert_eq!(*opacity,f32::from(51_u8)/255.0); assert_eq!(name, fixture["groupName"].as_str().unwrap()); assert!(matches!(&children[0], RasterLayerNode::Pixel { .. })); }
        _ => panic!("group must stay editable"),
    }
    let again = decoded_psd_from_raster_snapshot(&imported.snapshot, &mut || Ok(())).unwrap();
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(imported.snapshot);
    assert_eq!(again.document.composite, projected.document.composite);
    assert_eq!(again.document.layers[0].group.as_ref().unwrap().children[0].planes, projected.document.layers[0].group.as_ref().unwrap().children[0].planes);
}

#[test]
fn linked_image_mask_round_trips_as_editable_coverage() {
    use semio_s_artifact_raster_raster_model::{image_content_child_handle, RasterLayerMask};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("projection.json")).unwrap();
    let image = SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), width: 2, height: 1, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8: serde_json::from_value(fixture["rgba"].clone()).unwrap() }], icc: None, metadata: Vec::new() };
    let mut snapshot = raster_document_from_semio_image(image, "mask-fixture", "Fixture").unwrap();
    let mask_image = SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), width: 2, height: 1, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8: serde_json::from_value(fixture["maskRgba"].clone()).unwrap() }], icc: None, metadata: Vec::new() };
    let key = "mask".to_string();
    let handle = image_content_child_handle(&key, &mask_image).with_local_owner(std::sync::Arc::new(mask_image));
    snapshot.assets.insert(key.clone(), handle).unwrap();
    if let RasterLayerNode::Pixel { mask, .. } = &mut snapshot.layers[0] { *mask = Some(RasterLayerMask { enabled: true, linked: true, invert: true, width: Some(2), height: Some(1), image_key: Some(key), transform: Default::default() }); }
    let projected = decoded_psd_from_raster_snapshot(&snapshot, &mut || Ok(())).unwrap();
    assert!(projected.losses.iter().any(|loss| matches!(loss, RasterPsdExportLoss::MaskSource(_))));
    let layer = &projected.document.layers[0];
    let expected: Vec<u8> = serde_json::from_value(fixture["invertedMaskCoverage"].clone()).unwrap();
    assert_eq!(layer.plane(-2).unwrap(), expected);
    assert_eq!(layer.mask.as_ref().unwrap().rect, layer.rect);
    assert_eq!(layer.mask.as_ref().unwrap().default_color, 255);
    assert!(!layer.mask.as_ref().unwrap().disabled());
    let bytes = semio_s_artifact_stdio_psd::encode_psd(&projected.document, Default::default(), &mut |_| true).unwrap();
    let (decoded, _) = semio_s_artifact_stdio_psd::decode_psd(&bytes, Default::default(), &mut |_| true).unwrap();
    assert_eq!(decoded.layers[0].plane(-2).unwrap(), expected);
    let imported = super::super::raster_snapshot_from_decoded_psd(&decoded, &mut || Ok(())).unwrap();
    let again = decoded_psd_from_raster_snapshot(&imported.snapshot, &mut || Ok(())).unwrap();
    assert_eq!(again.document.layers[0].plane(-2).unwrap(), expected);
    assert_eq!(again.document.composite, projected.document.composite);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(imported.snapshot);
    if let RasterLayerNode::Pixel { mask: Some(mask), .. } = &mut snapshot.layers[0] { mask.enabled = false; mask.invert = false; }
    let disabled = decoded_psd_from_raster_snapshot(&snapshot, &mut || Ok(())).unwrap();
    assert!(disabled.document.layers[0].mask.as_ref().unwrap().disabled());
    let plain: Vec<u8> = serde_json::from_value(fixture["maskCoverage"].clone()).unwrap();
    assert_eq!(disabled.document.layers[0].plane(-2).unwrap(), plain);
    let bytes = semio_s_artifact_stdio_psd::encode_psd(&disabled.document, Default::default(), &mut |_| true).unwrap();
    let (decoded, _) = semio_s_artifact_stdio_psd::decode_psd(&bytes, Default::default(), &mut |_| true).unwrap();
    assert!(decoded.layers[0].mask.as_ref().unwrap().disabled());
    let imported = super::super::raster_snapshot_from_decoded_psd(&decoded, &mut || Ok(())).unwrap();
    assert!(matches!(&imported.snapshot.layers[0], RasterLayerNode::Pixel { mask: Some(mask), .. } if !mask.enabled));
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(imported.snapshot);
    if let RasterLayerNode::Pixel { mask: Some(mask), .. } = &mut snapshot.layers[0] { mask.linked = false; }
    assert!(matches!(decoded_psd_from_raster_snapshot(&snapshot, &mut || Ok(())), Err(RasterPsdExportError::Unsupported("mask placement"))));
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
}

#[test]
fn raw_stream_encodes_a_blank_transparent_canvas() {
    let snapshot = RasterSnapshot {
        schema: RASTER_DOCUMENT_SCHEMA.into(), id: "blank".into(),
        canvas: semio_s_artifact_raster_raster_model::RasterCanvas::centered(2, 1),
        title: None, guides: Vec::new(), layers: Vec::new(),
        assets: semio_s_artifact_raster_raster_model::RasterOwnedMap::new(),
    };
    let pages = [vec![0; 4], vec![0; 4]];
    let frame = PsdMergedFrame { width: 2, height: 1, pages: &pages, page_bytes: 4 };
    let mut stream = RasterPsdRawStream::new(&snapshot, 4096).unwrap();
    let mut scratch = Vec::with_capacity(RASTER_PSD_RECORD_BUFFER_BYTES);
    let mut bytes = Vec::new();
    let grant = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance;
    for _ in 0..256 {
        if stream.done() { break; }
        let mut output = [0; 32];
        let mut turn = semio_framework_job::OriginalRetirementPump::new().turn(32_768, u64::MAX, semio_framework_job::default_now_us, grant).unwrap();
        if let Some(step) = turn.with_effect(|effect| stream.advance(&snapshot, Some(&frame), &mut scratch, &mut output, effect)).unwrap().unwrap().0.result.unwrap() {
            bytes.extend_from_slice(&output[..step.written]);
        }
    }
    assert!(stream.done());
    let (decoded, _) = semio_s_artifact_stdio_psd::decode_psd(&bytes, Default::default(), &mut |_| true).unwrap();
    assert_eq!((decoded.width, decoded.height), (2, 1));
    assert!(decoded.layers.is_empty());
    assert_eq!(decoded.composite, vec![vec![0, 0]; 4]);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
}
