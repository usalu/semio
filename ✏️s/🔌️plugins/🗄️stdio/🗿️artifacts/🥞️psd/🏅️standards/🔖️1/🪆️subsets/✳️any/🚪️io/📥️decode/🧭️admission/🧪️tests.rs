//! 🧪️ Borrowed PSD and PSB section admission law.
use super::*;

#[test]
fn neutral_sections_are_borrowed_and_truncations_refused_in_order() {
    for line in include_str!("../../🧪️tests/🧫️fixtures/section-admission.txt").lines() {
        let f: Vec<_> = line.split('|').collect();
        let bytes: Vec<_> = f[2].as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();
        let mut admission = match PsdAdmission::new(&bytes, PsdLimits::default()) {
            Ok(value) => value, Err(_) => { assert_eq!(f[3], "header", "{}", f[0]); continue },
        };
        let mut spans = Vec::new(); let mut failure = None;
        for expected in ["colour", "resources", "layer", "composite"] {
            match admission.next_section() {
                Ok(Some(section)) => spans.push(section.bytes()),
                _ => { failure = Some(expected); break },
            }
        }
        assert_eq!(failure.unwrap_or("ok"), f[3], "{}", f[0]);
        if f[3] == "ok" {
            assert_eq!(spans, vec![b"ab".as_slice(), b"cde", b"fghi", b"xyz"], "{}", f[0]);
            for span in spans { let start = span.as_ptr() as usize; let base = bytes.as_ptr() as usize; assert!(start >= base && start + span.len() <= base + bytes.len()); }
            assert!(admission.next_section().unwrap().is_none());
        }
    }
}

#[test]
fn decoder_reports_resource_error_before_later_truncated_section() {
    let f: Vec<_> = include_str!("../../🧪️tests/🧫️fixtures/section-admission.txt").lines().find(|line| line.starts_with("layer-1|")).unwrap().split('|').collect();
    let bytes: Vec<_> = f[2].as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();
    assert!(matches!(super::super::PsdDecoder::new(&bytes, PsdLimits::default()), Err(PsdError::Truncated("the image resources"))));
    let mut limits = PsdLimits::default(); limits.maximum_file_bytes = bytes.len() - 1;
    assert!(matches!(PsdAdmission::new(&bytes, limits), Err(PsdError::Limit { what: "file bytes", .. })));
}

#[test]
fn owned_admission_resumes_original_spans_and_cancels() {
    for line in include_str!("../../🧪️tests/🧫️fixtures/section-admission.txt").lines() {
        let f: Vec<_> = line.split('|').collect();
        let bytes: Vec<_> = f[2].as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();
        let owned = bytes.clone(); let original = owned.as_ptr();
        let mut source = match PsdOwnedAdmission::new(owned, PsdLimits::default()) {
            Ok(value) => value, Err(failure) => { assert_eq!(f[3], "header", "{}", f[0]); assert_eq!(failure.bytes, bytes); continue },
        };
        assert_eq!(source.bytes().as_ptr(), original);
        assert_eq!(source.advance(0).unwrap().work, 0);
        let mut spans = Vec::new(); let mut failure = None;
        for expected in ["colour", "resources", "layer", "composite"] {
            let turn = source.advance(1);
            match turn {
                Ok(turn) => { assert_eq!(turn.work, 1); let span = turn.section.unwrap(); spans.push(source.bytes()[span.start..span.end].to_vec()); },
                Err(_) => { failure = Some(expected); break },
            }
        }
        assert_eq!(failure.unwrap_or("ok"), f[3], "{}", f[0]);
        if f[3] == "ok" {
            assert_eq!(spans, vec![b"ab".to_vec(), b"cde".to_vec(), b"fghi".to_vec(), b"xyz".to_vec()]);
            assert!(source.advance(1).unwrap().done);
        }
        source.cancel();
        assert!(matches!(source.advance(1), Err(PsdSourceFailure { work: 0, error: PsdError::Cancelled })));
        assert_eq!(source.into_bytes(), bytes);
    }
}

#[test]
fn owned_raw_composite_matches_neutral_and_imageio_witness() {
    let bytes = include_bytes!("../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").to_vec();
    let projection = include_str!("../../🧪️tests/🧫️fixtures/rgb8-raw-layers.json");
    let planes: Vec<Vec<u8>> = projection.split("\"composite\":[\"").nth(1).unwrap().split(']').next().unwrap().trim_end_matches('\"').split("\",\"").map(|s| s.as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect()).collect();
    let mut limits = PsdLimits::default(); limits.composite_only = true;
    let mut source = PsdOwnedAdmission::new(bytes.clone(), limits).unwrap();
    for _ in 0..4 { source.advance(1).unwrap(); }
    while !source.advance_resource(1).unwrap().done {}
    assert_eq!(source.begin_raw_composite(0).unwrap().work, 0);
    let start = source.begin_raw_composite(1).unwrap(); assert_eq!((start.width, start.height, start.output_bytes), (6, 4, 96));
    let mut output = Vec::new(); let mut chunk = [0; 12];
    assert_eq!(source.advance_raw_composite(&mut chunk, 0).unwrap().work, 0);
    loop { let turn = source.advance_raw_composite(&mut chunk, 3).unwrap(); output.extend_from_slice(&chunk[..turn.work * 4]); if turn.done { break } }
    let expected: Vec<_> = (0..24).flat_map(|i| [planes[0][i], planes[1][i], planes[2][i], 255]).collect();
    assert_eq!(output, expected);
    source.cancel(); assert!(matches!(source.advance_raw_composite(&mut chunk, 1), Err(PsdSourceFailure { work: 0, error: PsdError::Cancelled })));
    let mut truncated = bytes; truncated.pop(); let mut source = PsdOwnedAdmission::new(truncated, limits).unwrap();
    for _ in 0..4 { source.advance(1).unwrap(); }
    while !source.advance_resource(1).unwrap().done {}
    assert!(matches!(source.begin_raw_composite(1), Err(PsdSourceFailure { work: 1, error: PsdError::Truncated(_) })));
}

#[test]
fn owned_raw_composite_handles_alpha_and_refuses_unfunded_shapes() {
    let mut bytes = include_bytes!("../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").to_vec();
    bytes[12..14].copy_from_slice(&4_u16.to_be_bytes()); bytes.extend(0_u8..24);
    let mut limits = PsdLimits::default(); limits.composite_only = true;
    let mut source = PsdOwnedAdmission::new(bytes.clone(), limits).unwrap();
    for _ in 0..4 { source.advance(1).unwrap(); } while !source.advance_resource(1).unwrap().done {}
    source.begin_raw_composite(1).unwrap();
    let mut out = [0; 8]; let first = source.advance_raw_composite(&mut out, 1).unwrap();
    assert_eq!(first.work, 1); assert_eq!(out[3], 0); assert_eq!(&out[4..], &[0; 4]);
    let second = source.advance_raw_composite(&mut out, 2).unwrap(); assert_eq!(second.work, 2); assert_eq!((out[3], out[7]), (1, 2));
    limits.maximum_decoded_bytes = 95;
    let mut source = PsdOwnedAdmission::new(bytes, limits).unwrap();
    for _ in 0..4 { source.advance(1).unwrap(); } while !source.advance_resource(1).unwrap().done {}
    assert!(matches!(source.begin_raw_composite(1), Err(PsdSourceFailure { work: 1, error: PsdError::Limit { .. } })));
}

#[path = "../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod original_effect;

#[test]
fn owned_raw_output_denial_cancellation_and_retirement() {
    use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneClose}, RetainedWorkPoll};
    let mut limits = PsdLimits::default(); limits.composite_only = true;
    let bytes = include_bytes!("../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").to_vec();
    let pointer = bytes.as_ptr(); let mut source = PsdOwnedAdmission::new(bytes, limits).unwrap();
    for _ in 0..4 { source.advance(1).unwrap(); } while !source.advance_resource(1).unwrap().done {}
    source.begin_raw_composite(1).unwrap();
    let mut job = PsdRawOwnedJob::new(source).unwrap_or_else(|_| panic!("source refused"));
    let demand = job.next_demand(); assert_eq!(demand.capacity_bytes, 96);
    for line in include_str!("../../🧪️tests/🧫️fixtures/raw-owned-turns.csv").lines().skip(1) {
        let fields: Vec<_> = line.split(',').collect();
        let mut grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_depth: 1, ..Default::default() };
        let mut work = 1; match fields[1] { "items" => grant.maximum_items = 0, "copy" => grant.maximum_copy_bytes = demand.copy_bytes - 1, "capacity" => grant.maximum_capacity_bytes = demand.capacity_bytes - 1, "depth" => grant.maximum_depth = 0, "work" => work = 0, _ => panic!("unknown denial") }
        let mut actual = None; let (progress, receipt) = original_effect::with_effect(grant, work, &mut actual, |effect| job.advance(effect)).unwrap();
        assert_eq!(progress.pixels, 0, "{}", fields[0]); assert_eq!(receipt.retained_capacity_bytes, 0); assert_eq!(actual, None); assert_eq!(job.source_bytes().as_ptr(), pointer);
    }
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes + 4096, maximum_depth: 1, ..Default::default() };
    let mut actual = None; let (_, receipt) = original_effect::with_effect(grant, 1, &mut actual, |effect| job.advance(effect)).unwrap();
    assert_eq!(actual, Some(receipt.retained_capacity_bytes)); assert!(receipt.retained_capacity_bytes >= 96); let output = job.output().as_ptr();
    let grant = RetainedCloneGrant { maximum_items: 2, maximum_copy_bytes: 8, maximum_depth: 1, ..Default::default() };
    let (progress, _) = original_effect::with_effect(grant, 2, &mut None, |effect| job.advance(effect)).unwrap(); assert_eq!(progress.pixels, 2); assert_eq!(job.output().as_ptr(), output);
    job.cancel(); assert!(matches!(original_effect::with_effect(grant, 2, &mut None, |effect| job.advance(effect)), Err(PsdError::Cancelled))); assert_eq!(job.output().as_ptr(), output); assert_eq!(job.source_bytes().as_ptr(), pointer);
    let mut owned = Some(job); let mut close = RetainedCloneClose::default();
    let grant = RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX };
    for _ in 0..10000 { if owned.is_none() && close.is_empty() { break } original_effect::with_effect(grant, 1<<40, &mut None, |effect| { if close.is_empty() { close.begin_granted(&mut owned, effect).result.unwrap(); } else { match close.step_granted(4096, effect) { RetainedWorkPoll::Complete(turn) => { turn.result.unwrap(); }, RetainedWorkPoll::Pending { .. } => {} } } }); }
    assert!(owned.is_none() && close.is_empty());
}

#[test]
fn owned_raw_output_transfers_exact_neutral_pixels_for_psd_and_psb() {
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    let fixture = include_bytes!("../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd");
    let projection = include_str!("../../🧪️tests/🧫️fixtures/rgb8-raw-layers.json");
    let planes: Vec<Vec<u8>> = projection.split("\"composite\":[\"").nth(1).unwrap().split(']').next().unwrap().trim_end_matches('\"').split("\",\"").map(|s| s.as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect()).collect();
    for wide in [false, true] {
        let mut bytes = fixture.to_vec();
        if wide { bytes[4..6].copy_from_slice(&2_u16.to_be_bytes()); let at = 26 + 4 + 4; let length = u32::from_be_bytes(bytes[at..at+4].try_into().unwrap()) as u64; bytes.splice(at..at+4, length.to_be_bytes()); }
        let mut limits = PsdLimits::default(); limits.composite_only = true;
        let mut source = PsdOwnedAdmission::new(bytes, limits).unwrap();
        for _ in 0..4 { source.advance(1).unwrap(); } while !source.advance_resource(1).unwrap().done {}
        source.begin_raw_composite(1).unwrap(); let mut job = PsdRawOwnedJob::new(source).unwrap_or_else(|_| panic!("source refused"));
        let grant = RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_depth: 1, ..Default::default() };
        for _ in 0..100 { if job.progress().done { break } original_effect::with_effect(grant, 16, &mut None, |effect| job.advance(effect)).unwrap(); }
        assert!(job.progress().done); let pointer = job.output().as_ptr();
        let movement = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: std::mem::size_of::<PsdRawImage>(), maximum_depth: 1, ..Default::default() };
        let denied = RetainedCloneGrant { maximum_copy_bytes: movement.maximum_copy_bytes - 1, ..movement };
        assert!(original_effect::with_effect(denied, 1, &mut None, |effect| job.take_result(effect)).unwrap().is_none()); assert_eq!(job.output().as_ptr(), pointer);
        let (image, _) = original_effect::with_effect(movement, 1, &mut None, |effect| job.take_result(effect)).unwrap().unwrap();
        let expected: Vec<_> = (0..24).flat_map(|i| [planes[0][i], planes[1][i], planes[2][i], 255]).collect();
        assert_eq!((image.width, image.height), (6, 4)); assert_eq!(image.pixels.as_ptr(), pointer); assert_eq!(image.pixels, expected);
    }
}

#[test]
fn owned_rle_composites_match_neutral_and_independent_witness() {
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    for (bytes, projection, channels) in [
        (include_bytes!("../../🧪️tests/🧫️fixtures/rgb8-rle-groups.psd").as_slice(), include_str!("../../🧪️tests/🧫️fixtures/rgb8-rle-groups.json"), 4),
        (include_bytes!("../../🧪️tests/🧫️fixtures/psb-rgb8-rle.psb").as_slice(), include_str!("../../🧪️tests/🧫️fixtures/psb-rgb8-rle.json"), 3),
    ] {
        let planes: Vec<Vec<u8>> = projection.split("\"composite\":[\"").nth(1).unwrap().split(']').next().unwrap().trim_end_matches('\"').split("\",\"").map(|s| s.as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect()).collect();
        let mut limits = PsdLimits::default(); limits.composite_only = true;
        let mut source = PsdOwnedAdmission::new(bytes.to_vec(), limits).unwrap();
        for _ in 0..4 { source.advance(1).unwrap(); } while !source.advance_resource(1).unwrap().done {}
        let source_pointer = source.bytes().as_ptr(); let mut job = PsdRleOwnedJob::new(source).unwrap_or_else(|_| panic!("RLE source refused"));
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_depth: 1, ..Default::default() };
        let mut denied = false; let mut output_pointer = None;
        for _ in 0..100000 {
            if job.progress().done { break }
            let demand = job.next_demand();
            for axis in 0..5 {
                let mut short = grant; let mut work = 1;
                match axis { 0 => short.maximum_items = 0, 1 if demand.copy_bytes > 0 => short.maximum_copy_bytes = demand.copy_bytes - 1, 2 if demand.capacity_bytes > 0 => short.maximum_capacity_bytes = demand.capacity_bytes - 1, 3 => short.maximum_depth = 0, 4 => work = 0, _ => continue }
                let before = job.progress(); let output = job.output().as_ptr();
                let (_, receipt) = original_effect::with_effect(short, work, &mut None, |effect| job.advance(effect)).unwrap();
                assert_eq!(job.progress(), before); assert_eq!(receipt.retained_capacity_bytes, 0); assert_eq!(job.source_bytes().as_ptr(), source_pointer); assert_eq!(job.output().as_ptr(), output); denied = true;
            }
            let mut actual = None; let (_, receipt) = original_effect::with_effect(grant, 1, &mut actual, |effect| job.advance(effect)).unwrap();
            if receipt.retained_capacity_bytes > 0 { assert_eq!(actual, Some(receipt.retained_capacity_bytes)); }
            if !job.output().is_empty() { let pointer = job.output().as_ptr(); if let Some(old) = output_pointer { assert_eq!(old, pointer); } output_pointer = Some(pointer); }
        }
        assert!(denied && job.progress().done); let pointer = job.output().as_ptr();
        let movement = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: std::mem::size_of::<PsdRawImage>(), maximum_depth: 1, ..Default::default() };
        let (image, _) = original_effect::with_effect(movement, 1, &mut None, |effect| job.take_result(effect)).unwrap().unwrap();
        let expected: Vec<_> = (0..24).flat_map(|i| [planes[0][i], planes[1][i], planes[2][i], if channels == 4 { planes[3][i] } else { 255 }]).collect();
        assert_eq!((image.width, image.height), (6, 4)); assert_eq!(image.pixels.as_ptr(), pointer); assert_eq!(image.pixels, expected);
    }
}

#[test]
fn owned_rle_cancellation_retains_source_and_output_for_close() {
    use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneClose}, RetainedWorkPoll};
    let mut limits = PsdLimits::default(); limits.composite_only = true;
    let mut source = PsdOwnedAdmission::new(include_bytes!("../../🧪️tests/🧫️fixtures/rgb8-rle-groups.psd").to_vec(), limits).unwrap();
    for _ in 0..4 { source.advance(1).unwrap(); } while !source.advance_resource(1).unwrap().done {}
    let original = source.bytes().as_ptr(); let mut job = PsdRleOwnedJob::new(source).unwrap_or_else(|_| panic!("RLE source refused"));
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: usize::MAX, maximum_depth: 1 };
    for _ in 0..100000 { if !job.output().is_empty() { break } original_effect::with_effect(grant, 1, &mut None, |effect| job.advance(effect)).unwrap(); }
    let output = job.output().as_ptr(); job.cancel(); assert!(matches!(original_effect::with_effect(grant, 1, &mut None, |effect| job.advance(effect)), Err(PsdError::Cancelled))); assert_eq!(job.output().as_ptr(), output); assert_eq!(job.source_bytes().as_ptr(), original);
    let mut owner = Some(job); let mut close = RetainedCloneClose::default();
    let grant = RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX };
    for _ in 0..10000 { if owner.is_none() && close.is_empty() { break } original_effect::with_effect(grant, 1<<40, &mut None, |effect| { if close.is_empty() { close.begin_granted(&mut owner, effect).result.unwrap(); } else { match close.step_granted(4096, effect) { RetainedWorkPoll::Complete(turn) => { turn.result.unwrap(); }, RetainedWorkPoll::Pending { .. } => {} } } }); }
    assert!(owner.is_none() && close.is_empty());
}

fn zip_fixture_source(fields: &[&str], data: &[u8]) -> PsdOwnedAdmission {
    let version: u16 = fields[1].parse().unwrap(); let method: u16 = fields[2].parse().unwrap(); let width: u32 = fields[3].parse().unwrap(); let height: u32 = fields[4].parse().unwrap(); let channels: u16 = fields[5].parse().unwrap();
    let mut bytes = b"8BPS".to_vec(); bytes.extend_from_slice(&version.to_be_bytes()); bytes.extend_from_slice(&[0; 6]); bytes.extend_from_slice(&channels.to_be_bytes()); bytes.extend_from_slice(&height.to_be_bytes()); bytes.extend_from_slice(&width.to_be_bytes()); bytes.extend_from_slice(&8_u16.to_be_bytes()); bytes.extend_from_slice(&3_u16.to_be_bytes()); bytes.extend_from_slice(&0_u32.to_be_bytes()); bytes.extend_from_slice(&0_u32.to_be_bytes()); if version == 2 { bytes.extend_from_slice(&0_u64.to_be_bytes()) } else { bytes.extend_from_slice(&0_u32.to_be_bytes()) } bytes.extend_from_slice(&method.to_be_bytes()); bytes.extend_from_slice(data);
    let mut limits = PsdLimits::default(); limits.composite_only = true; let mut source = PsdOwnedAdmission::new(bytes, limits).unwrap();
    for _ in 0..4 { source.advance(1).unwrap(); } while !source.advance_resource(1).unwrap().done {} source
}
fn zip_hex(value: &str) -> Vec<u8> { value.as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect() }

fn retire_zip_test<T: semio_framework_value::RetireOwned>(value: T) {
    use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneClose}, RetainedWorkPoll};
    let mut owner = Some(value); let mut close = RetainedCloneClose::default();
    let grant = RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX };
    for _ in 0..10000 { if owner.is_none() && close.is_empty() { break } original_effect::with_effect(grant, 1<<40, &mut None, |effect| { if close.is_empty() { close.begin_granted(&mut owner, effect).result.unwrap(); } else { match close.step_granted(4096, effect) { RetainedWorkPoll::Complete(turn) => { turn.result.unwrap(); }, RetainedWorkPoll::Pending { .. } => {} } } }); }
    assert!(owner.is_none() && close.is_empty());
}

#[test]
fn owned_zip_and_prediction_match_neutral_zlib_vectors() {
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    for line in include_str!("../../🧪️tests/🧫️fixtures/zip-owned-cases.txt").lines() {
        let fields: Vec<_> = line.split('|').collect(); let data = zip_hex(fields[6]); let expected = zip_hex(fields[7]); let source = zip_fixture_source(&fields, &data); let original = source.bytes().as_ptr();
        let mut job = PsdZipOwnedJob::new(source).unwrap_or_else(|_| panic!("{} refused", fields[0]));
        let grant = RetainedCloneGrant { maximum_items: 256, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_depth: 1, ..Default::default() };
        let mut pointer = None;
        for _ in 0..10000 {
            if job.progress().done { break }
            let demand = job.next_demand();
            for axis in 0..5 {
                let mut denied = grant; let mut work = 1024;
                match axis { 0 => denied.maximum_items = 0, 1 if demand.copy_bytes > 0 => denied.maximum_copy_bytes = demand.copy_bytes - 1, 2 if demand.capacity_bytes > 0 => denied.maximum_capacity_bytes = demand.capacity_bytes - 1, 3 => denied.maximum_depth = 0, 4 => work = 0, _ => continue }
                let before = job.progress(); let output = job.output().as_ptr(); let mut actual = None;
                let (_, receipt) = original_effect::with_effect(denied, work, &mut actual, |effect| job.advance(effect)).unwrap(); assert_eq!(job.progress(), before); assert_eq!(actual, None); assert_eq!(receipt.retained_capacity_bytes, 0); assert_eq!(job.output().as_ptr(), output); assert_eq!(job.source_bytes().as_ptr(), original);
            }
            let mut actual = None; let (_, receipt) = original_effect::with_effect(grant, 1024, &mut actual, |effect| job.advance(effect)).unwrap(); if receipt.retained_capacity_bytes > 0 { assert_eq!(actual, Some(receipt.retained_capacity_bytes)); }
            if !job.output().is_empty() { let current = job.output().as_ptr(); if let Some(old) = pointer { assert_eq!(old, current) } pointer = Some(current); }
        }
        assert!(job.progress().done, "{}", fields[0]); let output = job.output().as_ptr();
        let movement = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: std::mem::size_of::<PsdRawImage>(), maximum_depth: 1, ..Default::default() };
        let (image, _) = original_effect::with_effect(movement, 1, &mut None, |effect| job.take_result(effect)).unwrap().unwrap(); assert_eq!(image.pixels.as_ptr(), output); assert_eq!(image.pixels, expected, "{}", fields[0]); retire_zip_test(job); retire_zip_test(image);
    }
}

#[test]
fn owned_zip_rejects_checksum_truncation_and_trailing_data() {
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    let fields: Vec<_> = include_str!("../../🧪️tests/🧫️fixtures/zip-owned-cases.txt").lines().next().unwrap().split('|').collect();
    for fault in 0..3 {
        let mut data = zip_hex(fields[6]); match fault { 0 => { let last = data.len()-1; data[last] ^= 1; }, 1 => { data.pop(); }, _ => { let tail = data.len()-4; data.insert(tail, 0); } }
        let source = zip_fixture_source(&fields, &data); let mut job = PsdZipOwnedJob::new(source).unwrap_or_else(|_| panic!("fixture header refused"));
        let grant = RetainedCloneGrant { maximum_items: 256, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_depth: 1, ..Default::default() };
        let mut refused = false; for _ in 0..10000 { match original_effect::with_effect(grant, 1024, &mut None, |effect| job.advance(effect)) { Ok((progress,_)) => assert!(!progress.done), Err(_) => { refused = true; break } } } assert!(refused, "fault {fault}"); retire_zip_test(job);
    }
}

#[test]
fn owned_zip_cancellation_retains_inflater_source_and_output_for_close() {
    use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneClose}, RetainedWorkPoll};
    let fields: Vec<_> = include_str!("../../🧪️tests/🧫️fixtures/zip-owned-cases.txt").lines().next().unwrap().split('|').collect(); let source = zip_fixture_source(&fields, &zip_hex(fields[6])); let original = source.bytes().as_ptr();
    let mut job = PsdZipOwnedJob::new(source).unwrap_or_else(|_| panic!("ZIP source refused"));
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: usize::MAX, maximum_depth: 1 };
    for _ in 0..10000 { if job.progress().written > 0 { break } original_effect::with_effect(grant, 2, &mut None, |effect| job.advance(effect)).unwrap(); }
    assert!(job.progress().written > 0); let output = job.output().as_ptr(); job.cancel(); assert!(matches!(original_effect::with_effect(grant, 2, &mut None, |effect| job.advance(effect)), Err(PsdError::Cancelled))); assert_eq!(job.source_bytes().as_ptr(), original); assert_eq!(job.output().as_ptr(), output);
    let mut owner = Some(job); let mut close = RetainedCloneClose::default(); let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
    original_effect::with_effect(denied, 2, &mut None, |effect| { close.begin_granted(&mut owner, effect).result.unwrap(); }); assert!(owner.is_some());
    let grant = RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX };
    for _ in 0..10000 { if owner.is_none() && close.is_empty() { break } original_effect::with_effect(grant, 1<<40, &mut None, |effect| { if close.is_empty() { close.begin_granted(&mut owner, effect).result.unwrap(); } else { match close.step_granted(4096, effect) { RetainedWorkPoll::Complete(turn) => { turn.result.unwrap(); }, RetainedWorkPoll::Pending { .. } => {} } } }); }
    assert!(owner.is_none() && close.is_empty());
}

#[test]
fn owned_zip_stops_at_original_cancellation_checkpoint() {
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    let fields: Vec<_> = include_str!("../../🧪️tests/🧫️fixtures/zip-owned-cases.txt").lines().next().unwrap().split('|').collect();
    let source = zip_fixture_source(&fields, &zip_hex(fields[6])); let mut job = PsdZipOwnedJob::new(source).unwrap_or_else(|_| panic!("ZIP source refused"));
    let grant = RetainedCloneGrant { maximum_items: 256, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_depth: 1, ..Default::default() };
    for _ in 0..100 { if job.progress().phase == 2 && job.next_demand().capacity_bytes == 0 { break } original_effect::with_effect(grant, 1024, &mut None, |effect| job.advance(effect)).unwrap(); }
    assert_eq!(job.progress().phase, 2); let mut remaining = 4;
    let (_, receipt) = original_effect::with_effect(grant, 1024, &mut None, |effect| job.advance_while(effect, &mut || { if remaining == 0 { false } else { remaining -= 1; true } })).unwrap();
    assert_eq!(remaining, 0); assert!(receipt.copied_items <= 3); let before = job.progress(); let output = job.output().to_vec();
    let (_, stopped) = original_effect::with_effect(grant, 1024, &mut None, |effect| job.advance_while(effect, &mut || false)).unwrap(); assert_eq!(stopped.copied_items, 0); assert_eq!(job.progress(), before); assert_eq!(job.output(), output);
    job.cancel(); retire_zip_test(job);
}

#[test]
fn owned_raw_editable_layers_match_neutral_geometry_and_planes() {
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    for line in include_str!("../../🧪️tests/🧫️fixtures/editable-raw-layers.txt").lines() {
        let fields: Vec<_> = line.split('|').collect(); let index: usize = fields[0].parse().unwrap();
        for bytes in [include_bytes!("../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").as_slice(), include_bytes!("../../🧪️tests/🧫️fixtures/rgb8-raw-layers-synthetic.psb").as_slice()] {
        let mut limits = PsdLimits::default(); limits.composite_only = false;
        let mut source = PsdOwnedAdmission::new(bytes.to_vec(), limits).unwrap();
        for _ in 0..4 { source.advance(1).unwrap(); } while !source.advance_resource(1).unwrap().done {} source.begin_layer_records(1).unwrap(); let original = source.bytes().as_ptr();
        let mut job = PsdRawLayerOwnedJob::new(source, index).unwrap_or_else(|_| panic!("layer refused"));
        let grant = RetainedCloneGrant { maximum_items: 256, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_depth: 1, ..Default::default() };
        for _ in 0..100000 {
            if job.progress().done { break } let demand = job.next_demand();
            for axis in 0..5 { let mut denied = grant; let mut work = 4096; match axis { 0 => denied.maximum_items=0, 1 if demand.copy_bytes>0 => denied.maximum_copy_bytes=demand.copy_bytes-1, 2 if demand.capacity_bytes>0 => denied.maximum_capacity_bytes=demand.capacity_bytes-1, 3 => denied.maximum_depth=0, 4 => work=0, _ => continue } let before=job.progress(); let (after,receipt)=original_effect::with_effect(denied,work,&mut None,|effect|job.advance(effect)).unwrap(); assert_eq!(before,after); assert_eq!(receipt.retained_capacity_bytes,0); assert_eq!(job.source_bytes().as_ptr(),original); }
            original_effect::with_effect(grant,4096,&mut None,|effect|job.advance(effect)).unwrap();
        }
        assert!(job.progress().done, "{}", index);
        let movement = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:std::mem::size_of::<PsdRawLayer>(), maximum_depth:1, ..Default::default() };
        let (layer,_) = original_effect::with_effect(movement,1,&mut None,|effect|job.take_result(effect)).unwrap().unwrap();
        let rect: Vec<i32> = fields[1].split(',').map(|x|x.parse().unwrap()).collect(); assert_eq!([layer.rect.top,layer.rect.left,layer.rect.bottom,layer.rect.right].as_slice(),rect.as_slice());
        assert_eq!(layer.opacity,fields[2].parse::<u8>().unwrap()); assert_eq!(layer.clipping,fields[3].parse::<u8>().unwrap()); assert_eq!(layer.flags,fields[4].parse::<u8>().unwrap()); assert_eq!(layer.blend_key.to_vec(),zip_hex(fields[5]));
        assert_eq!(layer.pixels,zip_hex(fields[6])); assert_eq!(&layer.source_bytes()[layer.extra.start..layer.extra.end],zip_hex(fields[9])); assert_eq!(layer.source_bytes().as_ptr(),original);
        if fields[7].is_empty() { assert!(layer.mask.is_none()); } else { let mask=layer.mask.as_ref().unwrap(); assert!(mask.has_plane); let rect:Vec<i32>=fields[7].split(',').map(|x|x.parse().unwrap()).collect(); assert_eq!([mask.rect.top,mask.rect.left,mask.rect.bottom,mask.rect.right].as_slice(),rect.as_slice()); assert_eq!(mask.pixels,zip_hex(fields[8])); assert_eq!(mask.default_color,fields[10].parse::<u8>().unwrap()); assert_eq!(mask.flags,fields[11].parse::<u8>().unwrap()); }
        retire_zip_test(job); retire_zip_test(layer);
        }
    }
}

#[test]
fn owned_raw_layer_refuses_compressed_channel_and_keeps_source() {
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    let mut limits = PsdLimits::default(); limits.composite_only = false;
    let mut probe = PsdOwnedAdmission::new(include_bytes!("../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").to_vec(), limits).unwrap();
    for _ in 0..4 { probe.advance(1).unwrap(); } while !probe.advance_resource(1).unwrap().done {} probe.begin_layer_records(1).unwrap();
    while !probe.advance_layer_record(1).unwrap().done {} let at = probe.layer_state.as_ref().unwrap().at; let mut bytes = probe.into_bytes(); bytes[at..at+2].copy_from_slice(&1_u16.to_be_bytes());
    let mut source = PsdOwnedAdmission::new(bytes, limits).unwrap(); for _ in 0..4 { source.advance(1).unwrap(); } while !source.advance_resource(1).unwrap().done {} source.begin_layer_records(1).unwrap(); let original = source.bytes().as_ptr();
    let mut job = PsdRawLayerOwnedJob::new(source,0).unwrap_or_else(|_| panic!("source refused")); let grant = RetainedCloneGrant { maximum_items: 256, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_depth: 1, ..Default::default() };
    let mut refused = false; for _ in 0..10000 { match original_effect::with_effect(grant,4096,&mut None,|effect|job.advance(effect)) { Ok((progress,_)) => assert!(!progress.done), Err(PsdError::UnsupportedCompression(1)) => { refused=true; break }, Err(error) => panic!("unexpected: {error:?}") } }
    assert!(refused); assert_eq!(job.source_bytes().as_ptr(),original); assert!(job.output().is_empty()); retire_zip_test(job);
}

#[test]
fn owned_raw_layer_cancellation_keeps_partial_source_and_outputs() {
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    let mut limits = PsdLimits::default(); limits.composite_only = false; let mut source = PsdOwnedAdmission::new(include_bytes!("../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").to_vec(), limits).unwrap();
    for _ in 0..4 { source.advance(1).unwrap(); } while !source.advance_resource(1).unwrap().done {} source.begin_layer_records(1).unwrap(); let original = source.bytes().as_ptr();
    let mut job = PsdRawLayerOwnedJob::new(source,2).unwrap_or_else(|_| panic!("source refused")); let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_depth: 1, ..Default::default() };
    for _ in 0..10000 { if job.progress().phase == 6 { break } original_effect::with_effect(grant,4096,&mut None,|effect|job.advance(effect)).unwrap(); }
    assert_eq!(job.progress().phase,6); let output = job.output().as_ptr(); let mut remaining = 4; let mut batch = grant; batch.maximum_items = 16; let (_, receipt) = original_effect::with_effect(batch,16,&mut None,|effect|job.advance_while(effect,&mut || { if remaining == 0 { false } else { remaining -= 1; true } })).unwrap(); assert_eq!(remaining,0); assert_eq!(receipt.copied_items,3); let before = job.progress(); let pixels = job.output().to_vec(); let (_, stopped) = original_effect::with_effect(batch,16,&mut None,|effect|job.advance_while(effect,&mut || false)).unwrap(); assert_eq!(stopped.copied_items,0); assert_eq!(job.progress(),before); assert_eq!(job.output(),pixels); job.cancel(); assert!(matches!(original_effect::with_effect(grant,4096,&mut None,|effect|job.advance(effect)),Err(PsdError::Cancelled))); assert_eq!(job.source_bytes().as_ptr(),original); assert_eq!(job.output().as_ptr(),output); retire_zip_test(job);
}
