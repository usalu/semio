//! 🧪️ Decoded PSD batch projection laws.
use super::*;
use semio_s_artifact_stdio_psd::{PsdGroup, PsdMask, PsdPlane};

#[test]
fn decoded_pixel_vectors_preserve_pixels_and_metadata() {
    for line in include_str!("🧪️fixtures/import.txt").lines() {
        let f: Vec<_> = line.split('|').collect();
        let rgba: Vec<u8> = f[1].split(',').map(|x| u8::from_str_radix(x,16).unwrap()).collect();
        let mut layer = PsdLayer { name: f[0].into(), rect: PsdRect { left: 0, top: 0, right: 1, bottom: 1 }, opacity: f[3].parse().unwrap(), blend: PsdBlend::from_name(f[4]).unwrap(), ..Default::default() };
        layer.set_visible(f[2] == "true");
        layer.planes = [(0,rgba[0]),(1,rgba[1]),(2,rgba[2]),(-1,rgba[3])].into_iter().map(|(id,value)| PsdPlane { id, data: vec![value] }).collect();
        let document = PsdDocument { width: 1, height: 1, depth: 8, color_mode: PsdColorMode::Rgb, source_color_mode: PsdColorMode::Rgb, layers: vec![layer], ..Default::default() };
        let result = raster_snapshot_from_decoded_psd(&document, &mut || Ok(())).unwrap();
        match &result.snapshot.layers[0] {
            RasterLayerNode::Pixel { visible, opacity, image_key: Some(key), .. } => {
                assert_eq!(*visible, f[2] == "true"); assert_eq!(*opacity, f32::from(f[3].parse::<u8>().unwrap()) / 255.0);
                let image = result.snapshot.assets.get(key).unwrap().local_owner::<SemioImageSnapshot>().unwrap();
                assert_eq!(image.frames[0].rgba8, rgba);
            }, _ => panic!("expected pixel"),
        }
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(result.snapshot);
    }
}

#[test]
fn editable_group_order_and_mask_outside_are_preserved() {
    let pixel = |name: &str| PsdLayer { name: name.into(), rect: PsdRect { left: 0, top: 0, right: 2, bottom: 1 }, planes: vec![PsdPlane { id: 0, data: vec![1,2] }, PsdPlane { id: 1, data: vec![3,4] }, PsdPlane { id: 2, data: vec![5,6] }], ..Default::default() };
    let mut bottom = pixel("bottom");
    bottom.mask = Some(PsdMask { rect: PsdRect { left: 1, top: 0, right: 2, bottom: 1 }, default_color: 255, flags: 2, parameters: vec![0, 0] });
    bottom.planes.push(PsdPlane { id: -2, data: vec![64] });
    let group = PsdLayer { name: "group".into(), group: Some(PsdGroup { open: true, children: vec![bottom, pixel("top")] }), ..Default::default() };
    let document = PsdDocument { width: 2, height: 1, depth: 8, color_mode: PsdColorMode::Rgb, source_color_mode: PsdColorMode::Rgb, layers: vec![group], ..Default::default() };
    let result = raster_snapshot_from_decoded_psd(&document, &mut || Ok(())).unwrap();
    let RasterLayerNode::Group { children, .. } = &result.snapshot.layers[0] else { panic!("expected group") };
    let RasterLayerNode::Pixel { name, mask: Some(mask), .. } = &children[0] else { panic!("expected mask") };
    assert_eq!(name, "bottom"); assert!(!mask.enabled);
    let mask_image = result.snapshot.assets.get(mask.image_key.as_ref().unwrap()).unwrap().local_owner::<SemioImageSnapshot>().unwrap();
    assert_eq!(mask_image.frames[0].rgba8, vec![255,255,255,255,64,64,64,255]);
    assert!(matches!(&children[1], RasterLayerNode::Pixel { name, .. } if name == "top"));
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(result.snapshot);
}

#[test]
fn missing_planes_and_unrepresented_mask_refinements_are_refused() {
    let layer = PsdLayer { rect: PsdRect { left: 0, top: 0, right: 1, bottom: 1 }, ..Default::default() };
    let mut document = PsdDocument { width: 1, height: 1, depth: 8, color_mode: PsdColorMode::Rgb, source_color_mode: PsdColorMode::Rgb, layers: vec![layer], ..Default::default() };
    assert!(matches!(raster_snapshot_from_decoded_psd(&document, &mut || Ok(())), Err(RasterPsdImportError::InvalidPlane)));
    document.layers[0].planes = (0..3).map(|id| PsdPlane { id, data: vec![0] }).collect();
    document.layers[0].mask = Some(PsdMask { flags: 16, ..Default::default() });
    assert!(matches!(raster_snapshot_from_decoded_psd(&document, &mut || Ok(())), Err(RasterPsdImportError::UnsupportedMask)));
    document.layers[0].mask = None;
    document.layers[0].rect = PsdRect { left: 1_000_001, top: 0, right: 1_000_002, bottom: 1 };
    assert!(matches!(raster_snapshot_from_decoded_psd(&document, &mut || Ok(())), Err(RasterPsdImportError::Limit)));
}

#[test]
fn cancelled_batch_returns_no_snapshot() {
    let layer = PsdLayer { rect: PsdRect { left: 0, top: 0, right: 1, bottom: 1 }, planes: (0..3).map(|id| PsdPlane { id, data: vec![0] }).collect(), ..Default::default() };
    let document = PsdDocument { width: 1, height: 1, depth: 8, color_mode: PsdColorMode::Rgb, source_color_mode: PsdColorMode::Rgb, layers: vec![layer.clone(), layer], ..Default::default() };
    let mut calls = 0;
    let mut checkpoint = || { calls += 1; if calls == 8 { Err("cancelled".into()) } else { Ok(()) } };
    assert!(matches!(raster_snapshot_from_decoded_psd(&document, &mut checkpoint), Err(RasterPsdImportError::Cancelled(_))));
}

#[test]
fn cancellation_interrupts_a_large_single_layer_conversion() {
    let pixels = 256 * 256;
    let layer = PsdLayer { name: "large".into(), rect: PsdRect { top: 0, left: 0, bottom: 256, right: 256 }, planes: (0..3).map(|id| semio_s_artifact_stdio_psd::PsdPlane { id, data: vec![7; pixels] }).collect(), ..Default::default() };
    let document = PsdDocument { width: 256, height: 256, depth: 8, color_mode: PsdColorMode::Rgb, layers: vec![layer], ..Default::default() };
    let mut calls = 0;
    let result = raster_snapshot_from_decoded_psd(&document, &mut || { calls += 1; if calls == 5 { Err("cancelled within layer".into()) } else { Ok(()) } });
    assert!(matches!(result, Err(RasterPsdImportError::Cancelled(message)) if message == "cancelled within layer"));
    assert_eq!(calls, 5);
}

#[test]
fn cancellation_interrupts_the_asset_hash() {
    let pixels = 256 * 256;
    let layer = PsdLayer { name: "large".into(), rect: PsdRect { top: 0, left: 0, bottom: 256, right: 256 }, planes: (0..3).map(|id| PsdPlane { id, data: vec![7; pixels] }).collect(), ..Default::default() };
    let document = PsdDocument { width: 256, height: 256, depth: 8, color_mode: PsdColorMode::Rgb, layers: vec![layer], ..Default::default() };
    let mut calls = 0;
    let result = raster_snapshot_from_decoded_psd(&document, &mut || { calls += 1; if calls == 8 { Err("cancelled in hash".into()) } else { Ok(()) } });
    assert!(matches!(result, Err(RasterPsdImportError::Cancelled(message)) if message == "cancelled in hash"));
    assert_eq!(calls, 8);
}
