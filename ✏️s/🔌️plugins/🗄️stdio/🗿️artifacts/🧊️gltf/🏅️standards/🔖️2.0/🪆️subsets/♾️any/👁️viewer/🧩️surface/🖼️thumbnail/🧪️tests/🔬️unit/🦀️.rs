//! 🧪️ A large PNG shrinks to a thumbnail that still decodes; a flat colour stays that colour.

use super::*;

#[test]
fn a_large_picture_is_box_filtered_to_the_thumbnail_side() {
    let pixels: Vec<u8> = std::iter::repeat_n([10_u8, 20, 30, 255], 512 * 256).flatten().collect();
    let (width, height, small) = reduce(512, 256, &pixels);
    assert_eq!((width, height), (128, 64));
    assert!(small.chunks_exact(4).all(|pixel| pixel == [10, 20, 30, 255]));
    let png = semio_framework_pixels_png::encode_png_rgba8(width, height, &small).expect("encodes");
    assert!(of_bytes(&png, "image/png").is_some_and(|source| source.starts_with("data:image/png;base64,")));
}

#[test]
fn oversized_preflight_matches_node_fixture_and_original_result() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("thumbnail-preflight.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let length=case["length"].as_u64().unwrap() as usize;let mut bytes=vec![49;length];
        match case["kind"].as_str().unwrap(){"jpeg"=>bytes[..3].copy_from_slice(&[0xff,0xd8,0xff]),"webp"=>{bytes[..4].copy_from_slice(b"RIFF");bytes[8..12].copy_from_slice(b"WEBP");},"png"=>bytes[..4].copy_from_slice(b"\x89PNG"),_=>{}}
        let mut encoded=semio_framework_io_base64::base64_standard_encode(&bytes);
        assert_eq!(&encoded[..16],case["prefix"].as_str().unwrap());
        if case["invalid"].as_bool().unwrap(){encoded.replace_range(20..21,"!");}
        assert_eq!(oversized_known_image(&encoded),case["preflight"].as_bool().unwrap());
        let uri=format!("data:image/example;base64,{encoded}");
        let reference=semio_framework_io_base64::base64_standard_decode(&encoded).ok().and_then(|bytes|of_bytes(&bytes,"image/example"));
        assert_eq!(of_data_uri(&uri),reference);
        assert_eq!(of_data_uri(&format!("DaTa:image/example;BaSe64,{encoded}")), reference);
    }
}

#[test]
fn concurrent_scaled_cache_misses_recheck_the_winner() {
    let mut state=1u32;let pixels:Vec<u8>=(0..256*256*4).map(|_|{state^=state<<13;state^=state>>17;state^=state<<5;state as u8}).collect();
    let png=Arc::new(semio_framework_pixels_png::encode_png_rgba8(256,256,&pixels).unwrap());
    assert!(png.len()>PASSED_BYTES);
    let barrier=Arc::new(std::sync::Barrier::new(4));
    let threads:Vec<_>=(0..4).map(|_|{let bytes=png.clone();let barrier=barrier.clone();std::thread::spawn(move||{barrier.wait();scaled(&bytes).unwrap()})}).collect();
    let values:Vec<_>=threads.into_iter().map(|thread|thread.join().unwrap()).collect();
    assert!(values.iter().all(|value|Arc::ptr_eq(value,&values[0])));
}

#[test]
fn a_ktx2_picture_is_shown_as_the_png_of_its_preview_level() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🚪️io/🧱️ktx2/🧪️tests/🧫️fixtures/ktx2.json")).expect("fixture");
    let ktx2 = semio_framework_io_base64::base64_standard_decode(fixture["textures"][0]["ktx2"].as_str().expect("ktx2")).expect("base64");
    let source = of_bytes(&ktx2, "image/ktx2").expect("shown");
    assert!(source.starts_with("data:image/png;base64,"), "{source}");
    assert_eq!(of_bytes(&ktx2[..40], "image/ktx2"), None);
}
