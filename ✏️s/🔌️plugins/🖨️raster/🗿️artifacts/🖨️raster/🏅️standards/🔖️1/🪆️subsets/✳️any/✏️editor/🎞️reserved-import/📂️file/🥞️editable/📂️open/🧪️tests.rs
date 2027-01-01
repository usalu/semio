//! 🧪️ Covers paid normal-file decoding and original retirement on an editable Photoshop fixture.
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;

const FILE: &[u8] = include_bytes!("../../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/mounted-editable-synthetic.psd");

#[test]
fn natural_photoshop_decode_delivers_one_complete_snapshot() {
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let mut bytes = Some(FILE.to_vec());
    let pointer = bytes.as_ref().unwrap().as_ptr();
    let mut owner = None;
    assert!(!caller.work_turn(grant, 0, |cx| PsdNaturalFileWork::admit_bytes(&mut bytes, &mut owner, cx)).unwrap());
    assert_eq!(bytes.as_ref().unwrap().as_ptr(), pointer);
    assert!(caller.work_turn(grant, 4096, |cx| PsdNaturalFileWork::admit_bytes(&mut bytes, &mut owner, cx)).unwrap());
    assert!(bytes.is_none());
    let NaturalFileDecodeOwner::Controlled(mut owner) = owner.unwrap() else { panic!("Photoshop requires a controlled decoder"); };
    let mut result = None;
    for _ in 0..8192 {
        let next = caller.work_turn(grant, 4096, |cx| owner.advance_funded(cx).map_err(|error| {
            match error {
                NaturalFileDecodeFailure::Original(error) => error,
                NaturalFileDecodeFailure::Format(_) => invalid("Photoshop acceptance fixture was refused").into(),
            }
        })).unwrap();
        if let NaturalFileDecodeStep::Complete { snapshot, progress } = next {
            assert_eq!(progress.consumed_input_bytes, FILE.len());
            assert_eq!(progress.decoded_items, 1);
            result = Some(snapshot);
            break;
        }
    }
    let snapshot = result.unwrap();
    assert_eq!((snapshot.canvas.width, snapshot.canvas.height), (2, 1));
    assert_eq!(snapshot.assets.len(), 3);
    assert_eq!(snapshot.layers.len(), 2);
    owner.begin_close();
    for _ in 0..1024 {
        if owner.terminal_is_empty() { break; }
        caller.turn(grant, |cx| cx.with_original_retirement(|cx| {
            let demand = owner.retirement_demands(PAGE)?;
            semio_framework_job::close_original_retained_effect_step(cx, demand, |effect| {
                owner.close_step(effect).map(|step| semio_framework_value::RetainedCloneStep::Progress(step.progress().unwrap_or_default()))
            })?;
            Ok(())
        })).unwrap();
    }
    assert!(owner.terminal_is_empty());
    caller.retire_owned(snapshot, grant);
}


const IMAGEIO_COMPOSITE: &[u8] = include_bytes!("../../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/imageio-rgb8.psd");

#[test]
fn natural_photoshop_open_accepts_imageio_composite() {
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let mut bytes = Some(IMAGEIO_COMPOSITE.to_vec());
    let mut owner = None;
    assert!(caller.work_turn(grant, 4096, |cx| PsdNaturalFileWork::admit_bytes(&mut bytes, &mut owner, cx)).unwrap());
    let NaturalFileDecodeOwner::Controlled(mut owner) = owner.unwrap() else { panic!("Photoshop requires a controlled decoder"); };
    let mut result = None;
    for _ in 0..200000 {
        let next = caller.work_turn(grant, 4096, |cx| owner.advance_funded(cx).map_err(|error| match error {
            NaturalFileDecodeFailure::Original(error) => error,
            NaturalFileDecodeFailure::Format(_) => invalid("ImageIO Photoshop fixture was refused").into(),
        })).unwrap();
        if let NaturalFileDecodeStep::Complete { snapshot, .. } = next { result = Some(snapshot); break; }
    }
    let snapshot = result.expect("composite must complete");
    assert_eq!((snapshot.canvas.width, snapshot.canvas.height), (5, 3));
    assert_eq!(snapshot.assets.len(), 1);
    assert_eq!(snapshot.layers.len(), 1);
    let semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel { image_key: Some(key), .. } = &snapshot.layers[0] else { panic!("composite layer requires its image asset"); };
    let image = semio_s_artifact_raster_raster_model::raster_asset_image_ref(snapshot.assets.get(key).unwrap()).unwrap();
    let expected: Vec<u8> = (0..15).flat_map(|at| {
        let component = |channel: usize| ((at % 5 * 40 + at / 5 * 7 + channel * 60) % 256) as u8;
        [component(0), component(1), component(2), 255]
    }).collect();
    assert_eq!(image.frames[0].rgba8, expected);
    owner.begin_close();
    for _ in 0..10000 {
        if owner.terminal_is_empty() { break; }
        if owner.original_close_demand().is_some() {
            caller.work_turn(grant, 4096, |cx| { owner.close_original_step(cx)?; Ok(()) }).unwrap();
        } else {
            caller.turn(grant, |cx| cx.with_original_retirement(|cx| {
                let demand = owner.retirement_demands(PAGE)?;
                semio_framework_job::close_original_retained_effect_step(cx, demand, |effect| owner.close_step(effect).map(|step| semio_framework_value::RetainedCloneStep::Progress(step.progress().unwrap_or_default())))?;
                Ok(())
            })).unwrap();
        }
    }
    assert!(owner.terminal_is_empty());
    caller.retire_owned(snapshot, grant);
}

#[test]
fn natural_composite_cancel_retires_original_and_partial_candidate() {
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let mut work = PsdNaturalFileWork::from_bytes(IMAGEIO_COMPOSITE.to_vec());
    for _ in 0..24 {
        caller.work_turn(grant, 4096, |cx| work.step(cx).map(|_| ())).unwrap();
    }
    work.begin_close();
    for _ in 0..10000 {
        if work.terminal_is_empty() { break; }
        if work.original_close_demand().is_some() {
            caller.work_turn(grant, 4096, |cx| { work.close_original_step(cx)?; Ok(()) }).unwrap();
        } else {
            caller.turn(grant, |cx| cx.with_original_retirement(|cx| {
                let demand = work.retirement_demands(PAGE)?;
                semio_framework_job::close_original_retained_effect_step(cx, demand, |effect| work.close_step(effect).map(|step| semio_framework_value::RetainedCloneStep::Progress(step.progress().unwrap_or_default())))?;
                Ok(())
            })).unwrap();
        }
    }
    assert!(work.terminal_is_empty());
}

#[test]
fn natural_photoshop_open_accepts_rgb16_zip_psb() {
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let mut bytes = Some(include_bytes!("../../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/psb-rgb16-zip-composite.psb").to_vec());
    let mut owner = None;
    assert!(caller.work_turn(grant, 4096, |cx| PsdNaturalFileWork::admit_bytes(&mut bytes, &mut owner, cx)).unwrap());
    let NaturalFileDecodeOwner::Controlled(mut owner) = owner.unwrap() else { panic!("Photoshop requires a controlled decoder"); };
    let mut result = None;
    for _ in 0..200000 {
        let next = caller.work_turn(grant, 4096, |cx| owner.advance_funded(cx).map_err(|error| match error {
            NaturalFileDecodeFailure::Original(error) => error,
            NaturalFileDecodeFailure::Format(_) => invalid("RGB16 PSB fixture was refused").into(),
        })).unwrap();
        if let NaturalFileDecodeStep::Complete { snapshot, .. } = next { result = Some(snapshot); break; }
    }
    let snapshot = result.expect("composite must complete");
    assert_eq!((snapshot.canvas.width, snapshot.canvas.height), (6, 4));
    assert_eq!(snapshot.assets.len(), 1);
    assert_eq!(snapshot.layers.len(), 1);
    let semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel { image_key: Some(key), .. } = &snapshot.layers[0] else { panic!("composite layer requires its image asset"); };
    let image = semio_s_artifact_raster_raster_model::raster_asset_image_ref(snapshot.assets.get(key).unwrap()).unwrap();
    assert_eq!(&image.frames[0].rgba8[..4], &[25, 32, 39, 255]);
    owner.begin_close();
    for _ in 0..10000 {
        if owner.terminal_is_empty() { break; }
        if owner.original_close_demand().is_some() {
            caller.work_turn(grant, 4096, |cx| { owner.close_original_step(cx)?; Ok(()) }).unwrap();
        } else {
            caller.turn(grant, |cx| cx.with_original_retirement(|cx| {
                let demand = owner.retirement_demands(PAGE)?;
                semio_framework_job::close_original_retained_effect_step(cx, demand, |effect| owner.close_step(effect).map(|step| semio_framework_value::RetainedCloneStep::Progress(step.progress().unwrap_or_default())))?;
                Ok(())
            })).unwrap();
        }
    }
    assert!(owner.terminal_is_empty());
    caller.retire_owned(snapshot, grant);
}
