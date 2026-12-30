use super::*;

#[test]
fn checkpoint_views_match_existing_layer_composite_and_mask() {
    let (document, _) = decode_psd(include_bytes!("../../🧪️tests/🧫️fixtures/rgb16-zip-prediction.psd"), Default::default(), &mut |_| true).unwrap();
    let layer = &document.layers[0];
    let mut go = || Ok::<(), ()>(());
    assert_eq!(document.layer_rgba8_with(layer, &mut go).unwrap(), document.layer_rgba8(layer));
    assert_eq!(document.composite_rgba8_with(&mut go).unwrap(), document.composite_rgba8());
    let (masked, _) = decode_psd(include_bytes!("../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd"), Default::default(), &mut |_| true).unwrap();
    let mask_layer = &masked.layers[2];
    let bounds = PsdRect { top: 0, left: 1, bottom: 2, right: 5 };
    let coverage = masked.mask_coverage8(mask_layer, bounds).unwrap();
    assert_eq!(masked.mask_coverage8_with(mask_layer, bounds, &mut go).unwrap().unwrap(), coverage);
    assert_eq!(masked.mask_rgba8_with(mask_layer, bounds, &mut go).unwrap().unwrap(), coverage.into_iter().flat_map(|v| [v, v, v, 255]).collect::<Vec<_>>());
}

#[test]
fn a_single_large_view_checks_and_cancels_within_the_layer() {
    let pixels = 256 * 256;
    let layer = PsdLayer { rect: PsdRect { top: 0, left: 0, bottom: 256, right: 256 }, planes: (0..3).map(|id| PsdPlane { id, data: vec![7; pixels] }).collect(), ..Default::default() };
    let document = PsdDocument { width: 256, height: 256, depth: 8, color_mode: PsdColorMode::Rgb, ..Default::default() };
    let mut calls = 0;
    let error = document.layer_rgba8_with(&layer, &mut || { calls += 1; if calls == 2 { Err("cancel") } else { Ok(()) } });
    assert_eq!(error, Err("cancel"));
    assert_eq!(calls, 2);
}

#[test]
fn a_single_large_mask_view_can_cancel() {
    let rect = PsdRect { top: 0, left: 0, bottom: 256, right: 256 };
    let layer = PsdLayer { rect, mask: Some(PsdMask { rect, default_color: 0, flags: 0, parameters: Vec::new() }), planes: vec![PsdPlane { id: -2, data: vec![64; 256 * 256] }], ..Default::default() };
    let document = PsdDocument { depth: 8, ..Default::default() };
    let mut calls = 0;
    let result = document.mask_rgba8_with(&layer, rect, &mut || { calls += 1; if calls == 2 { Err("cancel") } else { Ok(()) } });
    assert_eq!(result, Err("cancel"));
    assert_eq!(calls, 2);
}
