//! 🧪️ Stored pictures decode to the pixels `sharp` reads from the same files, and the refusals name their reason.

use super::*;
use semio_framework_test_fixtures::fixture_text;

fn asset(row: &serde_json::Value) -> DrawingImageAsset {
    let data = base64_codec::base64_standard_decode(row["data"].as_str().unwrap().as_bytes()).unwrap();
    let info = probe(&data).unwrap();
    DrawingImageAsset { width: info.width, height: info.height, media_type: info.media_type.into(), source: DrawingImageSource::Inline { hash: content_hash(&data).into(), data } }
}

fn verify(asset: &DrawingImageAsset) -> VerifiedPicture<'_> {
    let mut cursor = AssetIntegrityCursor::default();
    while cursor.step(asset).is_none() {}
    cursor.verified(asset).unwrap()
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../🖼️picture-pixels/🧫️fixtures/🔣️.json")).unwrap()
}

fn bytes(row: &serde_json::Value) -> Vec<u8> {
    base64_codec::base64_standard_decode(row["data"].as_str().unwrap().as_bytes()).unwrap()
}

#[test]
fn asset_integrity_reads_the_exact_original_in_bounded_steps() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../✅️validation/🧪️asset-hash.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let asset = DrawingImageAsset {
            width: 1,
            height: 1,
            media_type: "image/png".into(),
            source: DrawingImageSource::Inline { hash: row["hash"].as_str().unwrap().into(), data: bytes(row) },
        };
        let mut cursor = AssetIntegrityCursor::default();
        let turns = asset.bytes().len().div_ceil(AssetIntegrityCursor::STEP_BYTES);
        for _ in 1..turns {
            assert_eq!(cursor.step(&asset), None, "{}", row["name"]);
        }
        assert_eq!(cursor.step(&asset), row["valid"].as_bool(), "{}", row["name"]);
        let swapped = asset.clone();
        assert_eq!(cursor.step(&swapped), Some(false), "{}", row["name"]);
    }
}

fn named<'a>(fixture: &'a serde_json::Value, name: &str) -> &'a serde_json::Value {
    fixture["pictures"].as_array().unwrap().iter().find(|row| row["name"] == name).unwrap()
}

fn assert_pixels(image: &RasterImage, expected: &serde_json::Value, tolerance: &serde_json::Value, name: &serde_json::Value) {
    assert_eq!((u64::from(image.width), u64::from(image.height)), (expected["width"].as_u64().unwrap(), expected["height"].as_u64().unwrap()), "{name}");
    let pixels = expected["pixels"].as_array().unwrap();
    let tolerance = tolerance.as_u64().unwrap() as u8;
    assert_eq!(image.pixels.len(), pixels.len(), "{name}");
    assert!(image.pixels.iter().zip(pixels).all(|(actual, pixel)| actual.abs_diff(pixel.as_u64().unwrap() as u8) <= tolerance), "{name}");
}

fn drive(job: &mut AssetPixelsJob, maximum_items: usize) -> Result<Arc<RasterImage>, PictureFault> {
    let stock = RetainedCloneGrant { maximum_items: 1 << 26, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 29, maximum_depth: 256 };
    let mut wallet = semio_framework_value::AuthoringWallet::new(stock, 1 << 28);
    for _ in 0..1_000_000 {
        let grant = RetainedCloneGrant { maximum_items, ..wallet.remaining() };
        let turn = wallet.run_invoked(grant, 1 << 20, |effect| job.advance(effect)).unwrap().unwrap();
        let (progress, receipt) = turn.output?;
        wallet.post(receipt).unwrap();
        if progress.done {
            return Ok(job.result().unwrap());
        }
    }
    panic!("the picture job did not finish");
}

fn decode(asset: &DrawingImageAsset, longest_side: Option<u32>) -> Arc<RasterImage> {
    drive(&mut AssetPixelsJob::new(asset, longest_side).unwrap(), 4096).unwrap()
}

#[test]
fn stored_pictures_decode_to_the_oracle_pixels() {
    for row in fixture()["pictures"].as_array().unwrap() {
        let asset = asset(row);
        let upright = &row["upright"];
        assert_eq!((u64::from(asset.width), u64::from(asset.height)), (upright["width"].as_u64().unwrap(), upright["height"].as_u64().unwrap()));
        assert_eq!(Some(probe(&bytes(row)).unwrap().orientation), Orientation::from_exif(row["orientation"].as_u64().unwrap() as u16), "{}", row["name"]);
        let image = decode(&asset, None);
        assert_pixels(&image, upright, &row["tolerance"], &row["name"]);
        if !row["normalized"].is_null() { assert_pixels(&image, &row["normalized"], &serde_json::json!(0), &row["name"]); }
        assert!(cached(&key(&asset), None).is_some());
        assert!(Arc::ptr_eq(&original(&verify(&asset)), &original(&verify(&asset.clone()))), "one shared original per content");
        assert_eq!(data_uri(&asset), format!("data:{};base64,{}", row["mediaType"].as_str().unwrap(), row["data"].as_str().unwrap()));
        let averaged = &row["averaged"];
        let longest_side = averaged["longestSide"].as_u64().unwrap() as u32;
        let image = decode(&asset, Some(longest_side));
        assert_pixels(&image, averaged, &row["tolerance"], &row["name"]);
        if !row["normalizedAveraged"].is_null() { assert_pixels(&image, &row["normalizedAveraged"], &serde_json::json!(0), &row["name"]); }
        assert!(cached(&key(&asset), Some(longest_side)).is_some());
    }
}

#[test]
fn other_files_are_refused_with_their_reason() {
    assert_eq!(probe(b"GIF89a"), Err(PictureFault::Unreadable));
    assert_eq!(probe(&[0xff, 0xd8, 0xff, 0xc0, 0, 20, 8, 0, 1, 0, 1, 4, 1, 17, 0, 2, 17, 0, 3, 17, 0, 4, 17, 0]), Err(PictureFault::Variant));
    assert_eq!(probe(&vec![0; PICTURE_FILE_LIMIT + 1]), Err(PictureFault::FileTooLarge));
    let mut header = bytes(named(&fixture(), "png-palette"));
    header[16..24].copy_from_slice(&[0, 1, 0, 0, 0, 1, 0, 0]);
    assert_eq!(probe(&header), Err(PictureFault::TooManyPixels));
}

#[test]
fn a_cmyk_jpeg_is_refused_with_its_code() {
    for row in fixture()["refused"].as_array().unwrap() {
        assert_eq!(probe(&bytes(row)).unwrap_err().code(), row["code"].as_str().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn a_truncated_file_is_unreadable_while_it_decodes() {
    let mut picture = asset(named(&fixture(), "jpeg-progressive"));
    let DrawingImageSource::Inline { data, .. } = &mut picture.source;
    data.truncate(data.len() - 20);
    let outcome = AssetPixelsJob::new(&picture, None).and_then(|mut job| drive(&mut job, 4096));
    assert_eq!(outcome.err(), Some(PictureFault::Unreadable));
}

#[test]
fn small_grants_reach_the_same_pixels_and_a_cancelled_job_refuses() {
    let fixture = fixture();
    let row = named(&fixture, "png-rgba-orientation-7");
    let picture = asset(row);
    assert_pixels(&drive(&mut AssetPixelsJob::new(&picture, None).unwrap(), 64).unwrap(), &row["upright"], &row["tolerance"], &row["name"]);
    let mut job = AssetPixelsJob::new(&picture, None).unwrap();
    job.cancel();
    assert_eq!(drive(&mut job, 4096).err(), Some(PictureFault::Unreadable));
}

fn admit(source: Vec<u8>) -> Result<DrawingImageAsset, PictureFault> {
    let mut job = AdmissionJob::new(source)?;
    for _ in 0..100_000 {
        if let Some(asset) = job.advance()? {
            return Ok(asset);
        }
    }
    panic!("the admission did not finish");
}

fn segment(marker: u8, payload: &[u8]) -> Vec<u8> {
    [&[0xff, marker][..], &u16::try_from(payload.len() + 2).unwrap().to_be_bytes(), payload].concat()
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|window| window == needle)
}

/// 📍️ The third-party `png` reader sees the location text in the file a camera wrote and none in the stored one.
#[test]
fn a_png_keeps_its_pixels_and_loses_its_location() {
    let mut source = Vec::new();
    let mut encoder = png::Encoder::new(&mut source, 2, 1);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.add_text_chunk("Location".into(), "47.3769 N 8.5417 E".into()).unwrap();
    encoder.write_header().unwrap().write_image_data(&[1, 2, 3, 255, 4, 5, 6, 255]).unwrap();
    let read = |file: &[u8]| {
        let mut reader = png::Decoder::new(std::io::Cursor::new(file.to_vec())).read_info().unwrap();
        let mut pixels = vec![0; reader.output_buffer_size()];
        reader.next_frame(&mut pixels).unwrap();
        reader.finish().unwrap();
        (pixels, reader.info().uncompressed_latin1_text.len())
    };
    let asset = admit(source.clone()).unwrap();
    assert_eq!(read(&source).1, 1);
    assert_eq!(read(asset.bytes()), (read(&source).0, 0));
    assert!(!contains(asset.bytes(), b"47.3769"));
}

#[test]
fn a_jpeg_loses_camera_and_location_text_and_keeps_its_orientation() {
    let row = fixture()["pictures"].as_array().unwrap().iter().find(|row| row["mediaType"] == "image/jpeg").unwrap().clone();
    let plain = bytes(&row);
    let source = [&plain[..2], &segment(0xfe, b"SECRET-CAMERA 47.3769 N"), &segment(0xe1, b"http://ns.adobe.com/xap/1.0/\0<x>SECRET-PLACE</x>"), &plain[2..]].concat();
    let asset = admit(source).unwrap();
    assert!(!contains(asset.bytes(), b"SECRET"));
    assert_eq!(semio_framework_pixels::encoded_orientation(asset.bytes()), semio_framework_pixels::encoded_orientation(&plain));
    assert_eq!((asset.width, asset.height), { let info = probe(&plain).unwrap(); (info.width, info.height) });
}

#[test]
fn the_stored_hash_names_the_stored_bytes_and_survives_a_second_admission() {
    for row in fixture()["pictures"].as_array().unwrap() {
        let asset = admit(bytes(row)).unwrap();
        assert_eq!(asset.hash().to_string_owner(), content_hash(asset.bytes()), "{}", row["name"]);
        assert_eq!(admit(asset.bytes().to_vec()).unwrap(), asset, "{}", row["name"]);
        assert_eq!(admit(bytes(row)).unwrap(), asset, "{}", row["name"]);
    }
}

#[test]
fn broken_and_truncated_files_are_not_admitted() {
    for row in fixture()["pictures"].as_array().unwrap() {
        let file = bytes(row);
        assert_eq!(admit(file[..file.len() / 2].to_vec()), Err(PictureFault::Unreadable), "{}", row["name"]);
        assert_eq!(admit(file[..10].to_vec()), Err(PictureFault::Unreadable), "{}", row["name"]);
    }
    assert_eq!(admit(b"not a picture".to_vec()), Err(PictureFault::Unreadable));
}

fn shaded(rule: &str, width: u32, height: u32) -> Vec<[u8; 4]> {
    (0..height).flat_map(|y| (0..width).map(move |x| {
        let noise = (x * 7919 + y * 104_729 + 1).wrapping_mul(2_654_435_761);
        match rule {
            "flat" => [12, 200, 99, 255],
            "gradient" => [x as u8, y as u8, (x + y) as u8, 255],
            "noise" => [noise as u8, (noise >> 8) as u8, (noise >> 16) as u8, 255],
            _ => [200, x as u8, 30, if y & 1 == 1 { 0 } else { 128 }],
        }
    })).collect()
}

#[test]
fn converted_pictures_are_written_the_same_way_everywhere() {
    for row in fixture()["encoded"].as_array().unwrap() {
        let (width, height) = (row["width"].as_u64().unwrap() as u32, row["height"].as_u64().unwrap() as u32);
        let pixels = shaded(row["rule"].as_str().unwrap(), width, height);
        let mut job = EncodeJob::new(width, height, pixels.clone()).unwrap();
        let file = loop {
            let before = job.progress().0;
            let done = job.advance().unwrap();
            assert!(job.progress().0 - before <= ENCODE_STEP_BYTES);
            if let Some(file) = done {
                break file;
            }
        };
        assert_eq!((file.len() as u64, content_hash(&file).as_str()), (row["bytes"].as_u64().unwrap(), row["sha256"].as_str().unwrap()), "{row}");
        let mut decoder = png::Decoder::new(std::io::Cursor::new(&file));
        decoder.set_transformations(png::Transformations::EXPAND);
        let mut reader = decoder.read_info().unwrap();
        let mut read = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut read).unwrap();
        let channels = info.color_type.samples();
        assert!(read.chunks_exact(channels).zip(&pixels).all(|(read, pixel)| read == &pixel[..channels]), "{row}");
    }
}


#[test]
fn decoded_cache_limit_preserves_oversize_callers_and_lru_entries() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../🖼️picture-pixels/🧫️fixtures/🔣️cache-limit.json")).unwrap();
    let limit = fixture["limit"].as_u64().unwrap() as usize;
    let mut entries: Vec<Cached> = Vec::new();
    for step in fixture["steps"].as_array().unwrap() {
        let selector = |row: &serde_json::Value| ([row["key"].as_u64().unwrap() as u8; 32], row["side"].as_u64().map(|side| side as u32));
        if let Some(row) = step.get("put") {
            let (key, side) = selector(row);
            let bytes = row["bytes"].as_u64().unwrap() as usize;
            let decoded = match row["kind"].as_str().unwrap() {
                "flat" => Decoded::Flat(Arc::new(RasterImage { width: 1, height: 1, pixels: vec![0; bytes] })),
                "pages" => Decoded::Pages(Arc::new(PagedRaster { width: 1, height: 1, samples: std::iter::repeat([0; 4]).take(bytes / 4).collect() })),
                _ => panic!("unknown fixture kind"),
            };
            place_in(&mut entries, key, side, decoded, limit);
        } else {
            let (key, side) = selector(&step["touch"]);
            let index = entries.iter().position(|(id, size, _)| *id == key && *size == side).unwrap();
            let entry = entries.remove(index); entries.push(entry);
        }
        let observed: Vec<serde_json::Value> = entries.iter().map(|(key, side, decoded)| serde_json::json!([key[0], side, match decoded { Decoded::Flat(_) => "flat", Decoded::Pages(_) => "pages" }, decoded.bytes()])).collect();
        assert_eq!(observed, *step["expected"].as_array().unwrap());
        assert!(entries.iter().map(|entry| entry.2.bytes()).sum::<usize>() <= limit);
    }
}

#[test]
fn completed_picture_is_owned_even_without_a_cache_entry() {
    let picture = asset(named(&fixture(), "png-palette"));
    let mut job = AssetPixelsJob::new(&picture, None).unwrap();
    let image = Arc::new(RasterImage { width: 1, height: 1, pixels: vec![1, 2, 3, 4] });
    job.result = Some(semio_framework_pixels::retirement::RasterLease(Arc::clone(&image)));
    job.phase = 4;
    assert!(Arc::ptr_eq(&job.result().unwrap(), &image));
}

#[test]
fn shared_original_is_a_sized_owner_with_reclaimable_weak_tail(){
 let mut source=asset(named(&fixture(),"png-palette"));let DrawingImageSource::Inline{hash,data}=&mut source.source;
 data.extend_from_slice(b"semio-sized-original-custody");*hash=content_hash(data).into();let expected=data.clone();
 let first:Arc<Vec<u8>>=original(&verify(&source));let second:Arc<Vec<u8>>=original(&verify(&source));assert!(Arc::ptr_eq(&first,&second));
 let weak=Arc::downgrade(&first);drop(first);let recovered=Arc::into_inner(second).expect("the final strong owner yields the original vector");
 assert_eq!(recovered,expected);assert!(weak.upgrade().is_none());
}

#[test]
fn paged_scene_picture_encodes_the_bounded_picker_preview() {
    let row = named(&fixture(), "png-palette").clone();
    let picture = asset(&row);
    let image = decode(&picture, None);
    let pages = Arc::new(PagedRaster { width: image.width, height: image.height, samples: image.pixels.chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]).collect() });
    for (index, expected) in row["upright"]["pixels"].as_array().unwrap().chunks_exact(4).enumerate() {
        let actual = pages.samples.get(index).copied().unwrap();
        for (channel, expected) in actual.iter().zip(expected) {
            assert!(channel.abs_diff(expected.as_u64().unwrap() as u8) <= row["tolerance"].as_u64().unwrap() as u8);
        }
    }
    assert!(pages.samples.get(image.pixels.len() / 4).is_none());
    let (_, _, expected) = crate::thumbnail::thumbnail(image.width, image.height, crate::thumbnail::THUMBNAIL_EDGE, |index| image.pixels[index * 4..index * 4 + 4].try_into().unwrap()).unwrap();
    let png = pattern_preview_png_from_samples(image.width, image.height, |index| pages.samples.get(index).copied().unwrap()).unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(png)).read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!((info.width, info.height), (image.width, image.height));
    assert_eq!(&pixels[..info.buffer_size()], expected);
}
