//! 🧪️ Original PSD import source and output ownership.
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;

#[test]
fn raw_psd_source_waits_for_grants_and_produces_private_pixels() {
    let mut bytes = Some(include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").to_vec());
    let pointer = bytes.as_ref().unwrap().as_ptr(); let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock(); let mut denied = grant; denied.maximum_items = 0;
    let mut adapter = PsdIngress::default(); let mut construction = OriginalConstructionAdmission::default(); let mut failure = None;
    caller.work_turn(denied, 4096, |cx| { assert!(!adapter.step(&mut bytes, &mut construction, &mut failure, cx)?); Ok(()) }).unwrap();
    assert_eq!(bytes.as_ref().unwrap().as_ptr(), pointer); assert!(adapter.source.is_none());
    for _ in 0..10000 { if adapter.ready() { break } caller.work_turn(grant, 4096, |cx| { adapter.step(&mut bytes, &mut construction, &mut failure, cx)?; Ok(()) }).unwrap(); }
    assert!(adapter.ready()); assert!(bytes.is_none()); let result = adapter.result.as_ref().unwrap();
    assert_eq!((result.width, result.height, result.pixels.len()), (6, 4, 96));
    assert_eq!(&result.pixels[..4], &[24,31,38,255]);
    for _ in 0..10000 { if adapter.empty() && construction.terminal_is_empty() { break } caller.work_turn(grant, 4096, |cx| { if !construction.terminal_is_empty() { construction.close_step(cx)?; return Ok(()) } let demand = adapter.close_demands(cx.retained_grant().maximum_copy_bytes)?; semio_framework_job::close_original_effect_step(cx, demand, |effect| adapter.close_step(effect.grant().maximum_copy_bytes, effect))?; Ok(()) }).unwrap(); }
    assert!(adapter.empty() && construction.terminal_is_empty()); caller.finish();
}

#[test]
fn flattened_notice_is_localized_and_names_losses() {
    assert!(psd_flatten_warning("en").contains("Layers and colour profile"));
    assert!(psd_flatten_warning("de").contains("Ebenen und Farbprofil"));
}

#[test]
fn dispatcher_hands_psd_pixels_to_existing_image_lane() {
    let mut bytes = Some(include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").to_vec());
    let original = bytes.as_ref().unwrap().as_ptr(); let mut caller = OriginalWorkFixture::new(); let grant = OriginalWorkFixture::stock(); let mut ingress = PngIngress::default();
    for _ in 0..10000 { if ingress.ready() { break } caller.work_turn(grant, 4096, |cx| { ingress.step(&mut bytes, cx)?; Ok(()) }).unwrap(); }
    assert!(ingress.ready()); assert!(ingress.flattened_psd()); assert!(bytes.is_none());
    let image = ingress.image.as_ref().unwrap(); assert_eq!((image.width, image.height), (6, 4)); assert_eq!(&image.pixels[..4], &[24,31,38,255]);
    assert_eq!(ingress.psd.job.as_ref().unwrap().source_bytes().as_ptr(), original);
    for _ in 0..10000 { if ingress.empty() && ingress.construction.terminal_is_empty() { break } caller.work_turn(grant, 4096, |cx| { if !ingress.construction.terminal_is_empty() { ingress.construction.close_step(cx)?; return Ok(()) } let demand = ingress.close_demands(cx.retained_grant().maximum_copy_bytes)?; semio_framework_job::close_original_effect_step(cx, demand, |effect| ingress.close_step(effect.grant().maximum_copy_bytes, effect))?; Ok(()) }).unwrap(); }
    assert!(ingress.empty()); caller.finish();
}

#[test]
fn dispatcher_accepts_raw_psb_and_retires_partial_cancelled_output() {
    let mut source = include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").to_vec();
    source[4..6].copy_from_slice(&2_u16.to_be_bytes()); let at = 26 + 4 + 4;
    let length = u32::from_be_bytes(source[at..at + 4].try_into().unwrap()) as u64; source.splice(at..at + 4, length.to_be_bytes());
    let pointer = source.as_ptr(); let mut bytes = Some(source); let mut caller = OriginalWorkFixture::new(); let grant = OriginalWorkFixture::stock(); let mut ingress = PngIngress::default();
    for _ in 0..10000 { if ingress.psd.job.as_ref().is_some_and(|job| job.progress().pixels > 0) { break } caller.work_turn(grant, 1, |cx| { ingress.step(&mut bytes, cx)?; Ok(()) }).unwrap(); }
    let job = ingress.psd.job.as_mut().expect("raw job"); assert!(job.progress().pixels > 0); assert_eq!(job.source_bytes().as_ptr(), pointer); job.cancel();
    let error = caller.work_turn(grant, 1, |cx| ingress.step(&mut bytes, cx).map(|_| ())).expect_err("cancelled PSD must refuse"); caller.retire_owned(error, grant);
    assert!(ingress.image.is_none());
    for _ in 0..10000 { if ingress.empty() && ingress.construction.terminal_is_empty() { break } caller.work_turn(grant, 4096, |cx| { if !ingress.construction.terminal_is_empty() { ingress.construction.close_step(cx)?; return Ok(()) } let demand = ingress.close_demands(cx.retained_grant().maximum_copy_bytes)?; semio_framework_job::close_original_effect_step(cx, demand, |effect| ingress.close_step(effect.grant().maximum_copy_bytes, effect))?; Ok(()) }).unwrap(); }
    assert!(ingress.empty()); caller.finish();
}

#[test]
fn malformed_psd_fails_without_private_image_and_retires_source() {
    let mut source = include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").to_vec(); source.pop();
    let pointer = source.as_ptr(); let mut bytes = Some(source); let mut ingress = PngIngress::default(); let mut caller = OriginalWorkFixture::new(); let grant = OriginalWorkFixture::stock(); let mut refused = false;
    for _ in 0..10000 { match caller.work_turn(grant, 4096, |cx| ingress.step(&mut bytes, cx).map(|_| ())) { Ok(()) => {}, Err(error) => { caller.retire_owned(error, grant); refused = true; break } } }
    assert!(refused); assert!(ingress.image.is_none()); assert_eq!(ingress.psd.source.as_ref().unwrap().bytes().as_ptr(), pointer);
    for _ in 0..10000 { if ingress.empty() && ingress.construction.terminal_is_empty() { break } caller.work_turn(grant, 4096, |cx| { if !ingress.construction.terminal_is_empty() { ingress.construction.close_step(cx)?; return Ok(()) } let demand = ingress.close_demands(cx.retained_grant().maximum_copy_bytes)?; semio_framework_job::close_original_effect_step(cx, demand, |effect| ingress.close_step(effect.grant().maximum_copy_bytes, effect))?; Ok(()) }).unwrap(); }
    assert!(ingress.empty()); caller.finish();
}

#[test]
fn dispatcher_decodes_neutral_packbits_psb_and_refuses_truncation() {
    for truncated in [false, true] {
        let mut source = include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/psb-rgb8-rle.psb").to_vec(); if truncated { source.pop(); }
        let pointer = source.as_ptr(); let mut bytes = Some(source); let mut ingress = PngIngress::default(); let mut caller = OriginalWorkFixture::new(); let grant = OriginalWorkFixture::stock(); let mut refused = false;
        for _ in 0..100000 { if ingress.ready() { break } match caller.work_turn(grant, 4096, |cx| ingress.step(&mut bytes, cx).map(|_| ())) { Ok(()) => {}, Err(error) => { caller.retire_owned(error, grant); refused = true; break } } }
        assert_eq!(refused, truncated);
        if truncated { assert!(ingress.image.is_none()); } else { let image = ingress.image.as_ref().unwrap(); assert_eq!((image.width, image.height), (6, 4)); assert_eq!(&image.pixels[..4], &[24,31,38,255]); }
        assert_eq!(ingress.psd.rle.as_ref().unwrap().source_bytes().as_ptr(), pointer);
        for _ in 0..10000 { if ingress.empty() && ingress.construction.terminal_is_empty() { break } caller.work_turn(grant, 4096, |cx| { if !ingress.construction.terminal_is_empty() { ingress.construction.close_step(cx)?; return Ok(()) } let demand = ingress.close_demands(cx.retained_grant().maximum_copy_bytes)?; semio_framework_job::close_original_effect_step(cx, demand, |effect| ingress.close_step(effect.grant().maximum_copy_bytes, effect))?; Ok(()) }).unwrap(); }
        assert!(ingress.empty()); caller.finish();
    }
}

#[test]
fn dispatcher_refuses_invalid_packbits_row_before_publication() {
    let mut source = include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/psb-rgb8-rle.psb").to_vec();
    let mut at = 26; for size in [4_usize, 4, 8] { let length = if size == 4 { u32::from_be_bytes(source[at..at+4].try_into().unwrap()) as usize } else { u64::from_be_bytes(source[at..at+8].try_into().unwrap()) as usize }; at += size + length; }
    let rows = u16::from_be_bytes(source[12..14].try_into().unwrap()) as usize * u32::from_be_bytes(source[14..18].try_into().unwrap()) as usize;
    source[at + 2 + rows * 4] = 127;
    let pointer = source.as_ptr(); let mut bytes = Some(source); let mut ingress = PngIngress::default(); let mut caller = OriginalWorkFixture::new(); let grant = OriginalWorkFixture::stock(); let mut refused = false;
    for _ in 0..100000 { match caller.work_turn(grant, 4096, |cx| ingress.step(&mut bytes, cx).map(|_| ())) { Ok(()) => {}, Err(error) => { caller.retire_owned(error, grant); refused = true; break } } }
    assert!(refused); assert!(ingress.image.is_none()); assert_eq!(ingress.psd.rle.as_ref().unwrap().source_bytes().as_ptr(), pointer);
    for _ in 0..10000 { if ingress.empty() && ingress.construction.terminal_is_empty() { break } caller.work_turn(grant, 4096, |cx| { if !ingress.construction.terminal_is_empty() { ingress.construction.close_step(cx)?; return Ok(()) } let demand = ingress.close_demands(cx.retained_grant().maximum_copy_bytes)?; semio_framework_job::close_original_effect_step(cx, demand, |effect| ingress.close_step(effect.grant().maximum_copy_bytes, effect))?; Ok(()) }).unwrap(); }
    assert!(ingress.empty()); caller.finish();
}

fn zip_fixture(fields: &[&str], fault: u8) -> Vec<u8> {
    let version: u16 = fields[1].parse().unwrap(); let method: u16 = fields[2].parse().unwrap(); let width: u32 = fields[3].parse().unwrap(); let height: u32 = fields[4].parse().unwrap(); let channels: u16 = fields[5].parse().unwrap();
    let mut compressed: Vec<u8> = fields[6].as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();
    if fault == 1 { let last = compressed.len()-1; compressed[last] ^= 1; } else if fault == 2 { let at = compressed.len()-4; compressed.insert(at, 0); }
    let mut bytes = b"8BPS".to_vec(); bytes.extend_from_slice(&version.to_be_bytes()); bytes.extend_from_slice(&[0; 6]); bytes.extend_from_slice(&channels.to_be_bytes()); bytes.extend_from_slice(&height.to_be_bytes()); bytes.extend_from_slice(&width.to_be_bytes()); bytes.extend_from_slice(&8_u16.to_be_bytes()); bytes.extend_from_slice(&3_u16.to_be_bytes()); bytes.extend_from_slice(&0_u32.to_be_bytes()); bytes.extend_from_slice(&0_u32.to_be_bytes()); if version == 2 { bytes.extend_from_slice(&0_u64.to_be_bytes()) } else { bytes.extend_from_slice(&0_u32.to_be_bytes()) } bytes.extend_from_slice(&method.to_be_bytes()); bytes.extend_from_slice(&compressed); bytes
}

#[test]
fn dispatcher_decodes_neutral_zip_and_refuses_invalid_trailers() {
    for line in include_str!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/zip-owned-cases.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        for fault in 0..3 {
            let source = zip_fixture(&fields, fault); let pointer = source.as_ptr(); let mut bytes = Some(source); let mut ingress = PngIngress::default(); let mut caller = OriginalWorkFixture::new(); let grant = OriginalWorkFixture::stock(); let mut refused = false;
            for _ in 0..100000 { if ingress.ready() { break } match caller.work_turn(grant, 4096, |cx| ingress.step(&mut bytes, cx).map(|_| ())) { Ok(()) => {}, Err(error) => { caller.retire_owned(error, grant); refused = true; break } } }
            assert_eq!(refused, fault != 0, "{} fault {}", fields[0], fault);
            if fault == 0 { let expected: Vec<u8> = fields[7].as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect(); assert_eq!(ingress.image.as_ref().unwrap().pixels, expected); } else { assert!(ingress.image.is_none()); }
            assert_eq!(ingress.psd.zip.as_ref().unwrap().source_bytes().as_ptr(), pointer);
            for _ in 0..10000 { if ingress.empty() && ingress.construction.terminal_is_empty() { break } caller.work_turn(grant, 4096, |cx| { if !ingress.construction.terminal_is_empty() { ingress.construction.close_step(cx)?; return Ok(()) } let demand = ingress.close_demands(cx.retained_grant().maximum_copy_bytes)?; semio_framework_job::close_original_effect_step(cx, demand, |effect| ingress.close_step(effect.grant().maximum_copy_bytes, effect))?; Ok(()) }).unwrap(); }
            assert!(ingress.empty()); caller.finish();
        }
    }
}

#[test]
fn dispatcher_decodes_rgb16_raw_rle_and_zip() {
    let cases: [(&[u8], Option<&str>); 4] = [
        (include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/imageio-rgb16.psd"), None),
        (include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/rgb16-zip-prediction.psd"), Some(include_str!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/rgb16-zip-prediction.json"))),
        (include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/psb-rgb16-zip.psb"), Some(include_str!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/psb-rgb16-zip.json"))),
        (include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/psb-rgb16-zip-composite.psb"), Some(include_str!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/psb-rgb16-zip-composite.json"))),
    ];
    for (case, (source, expected)) in cases.into_iter().enumerate() {
        let mut bytes = Some(source.to_vec()); let mut ingress = PngIngress::default(); let mut caller = OriginalWorkFixture::new(); let grant = OriginalWorkFixture::stock();
        let mut decode_grant = grant; if case == 1 { decode_grant.maximum_items = 1; }
        for _ in 0..100000 { if ingress.ready() { break } caller.work_turn(decode_grant, 4096, |cx| { ingress.step(&mut bytes, cx)?; Ok(()) }).unwrap(); }
        let image = ingress.image.as_ref().expect("16-bit composite must decode");
        if let Some(expected) = expected {
            let document: serde_json::Value = serde_json::from_str(expected).unwrap();
            for (pixel, rgba) in image.pixels.chunks_exact(4).enumerate() {
                for channel in 0..3 {
                    let plane = document["composite"][channel].as_str().unwrap();
                    let sample = u32::from_str_radix(&plane[pixel * 4..pixel * 4 + 4], 16).unwrap();
                    assert_eq!(rgba[channel], ((sample * 255 + 32767) / 65535) as u8);
                }
                assert_eq!(rgba[3], 255);
            }
        } else {
            assert_eq!((image.width, image.height), (5, 3));
            assert_eq!(&image.pixels[..4], &[0, 51, 101, 255]);
        }
        for _ in 0..10000 { if ingress.empty() && ingress.construction.terminal_is_empty() { break } caller.work_turn(grant, 4096, |cx| { if !ingress.construction.terminal_is_empty() { ingress.construction.close_step(cx)?; return Ok(()) } let demand = ingress.close_demands(cx.retained_grant().maximum_copy_bytes)?; semio_framework_job::close_original_effect_step(cx, demand, |effect| ingress.close_step(effect.grant().maximum_copy_bytes, effect))?; Ok(()) }).unwrap(); }
        assert!(ingress.empty()); caller.finish();
    }
}

#[test]
fn dispatcher_preserves_rgb16_raw_alpha() {
    let mut source = include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/imageio-rgb16.psd").to_vec();
    source[12..14].copy_from_slice(&4_u16.to_be_bytes());
    for index in 0..15_u16 { source.extend_from_slice(&(index * 4000).to_be_bytes()); }
    let mut bytes = Some(source); let mut ingress = PngIngress::default(); let mut caller = OriginalWorkFixture::new(); let grant = OriginalWorkFixture::stock();
    for _ in 0..100000 { if ingress.ready() { break } caller.work_turn(grant, 4096, |cx| { ingress.step(&mut bytes, cx)?; Ok(()) }).unwrap(); }
    let image = ingress.image.as_ref().expect("16-bit alpha composite must decode");
    for (index, rgba) in image.pixels.chunks_exact(4).enumerate() { assert_eq!(rgba[3], ((index as u32 * 4000 * 255 + 32767) / 65535) as u8); }
    for _ in 0..10000 { if ingress.empty() && ingress.construction.terminal_is_empty() { break } caller.work_turn(grant, 4096, |cx| { if !ingress.construction.terminal_is_empty() { ingress.construction.close_step(cx)?; return Ok(()) } let demand = ingress.close_demands(cx.retained_grant().maximum_copy_bytes)?; semio_framework_job::close_original_effect_step(cx, demand, |effect| ingress.close_step(effect.grant().maximum_copy_bytes, effect))?; Ok(()) }).unwrap(); }
    assert!(ingress.empty()); caller.finish();
}

#[test]
fn rgb16_transparent_composite_preserves_source_but_renders_black() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️transparent.json")).unwrap();
    let mut source = include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/imageio-rgb16.psd").to_vec();
    source[12..14].copy_from_slice(&4_u16.to_be_bytes());
    for index in 0..15 { source.extend_from_slice(&(if index == 0 { 0_u16 } else { u16::MAX }).to_be_bytes()); }
    let mut bytes=Some(source);let mut ingress=PngIngress::default();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();
    for _ in 0..100_000 { if ingress.ready() {break} caller.work_turn(grant,4096,|cx| {ingress.step(&mut bytes,cx)?;Ok(())}).unwrap(); }
    let decoded: Vec<u8>=serde_json::from_value(fixture["decoded"].clone()).unwrap();
    assert_eq!(&ingress.image.as_ref().unwrap().pixels[..8],decoded.as_slice());
    let mut builder=RasterCandidateBuilder::default();let mut candidate=None;
    for _ in 0..10_000 { if candidate.is_some(){break} caller.work_turn(grant,4096,|cx| {builder.step(&mut ingress,&mut candidate,cx)?;Ok(())}).unwrap(); }
    let mut candidate=candidate.expect("decoded PSD candidate");
    let image=candidate.1.take().expect("candidate image");
    let document=semio_s_artifact_raster_raster_io::raster_document_from_semio_image(image,"rgb16-alpha","RGB16 alpha").unwrap();
    let composed=semio_s_artifact_raster_raster_io::raster_composite_image_with(&document,&mut ||Ok(())).unwrap();
    let expected: Vec<u8>=serde_json::from_value(fixture["composited"].clone()).unwrap();
    assert_eq!(&composed.frames[0].rgba8[..8],expected.as_slice());
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
    caller.retire_owned(composed,grant);caller.retire_owned(candidate,grant);
    for _ in 0..10_000 { if builder.empty() && builder.construction.terminal_is_empty(){break} caller.work_turn(grant,4096,|cx| {if !builder.construction.terminal_is_empty(){builder.construction.close_step(cx)?;return Ok(())}let demand=builder.close_demands(cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|builder.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap(); }
    for _ in 0..10_000 { if ingress.empty() && ingress.construction.terminal_is_empty(){break} caller.work_turn(grant,4096,|cx| {if !ingress.construction.terminal_is_empty(){ingress.construction.close_step(cx)?;return Ok(())}let demand=ingress.close_demands(cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|ingress.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap(); }
    assert!(builder.empty() && ingress.empty());caller.finish();
}
