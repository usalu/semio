//! 🧪️ Neutral samples and retained allocation laws for Raster PSD planes.
use super::*;
use semio_framework_value::retained_clone::RetainedCloneGrant;

#[path = "../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod original_effect;

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant {
        maximum_items: 256,
        maximum_copy_bytes: 4096,
        maximum_capacity_bytes: 4096,
        maximum_release_bytes: 4096,
        maximum_depth: 4,
    }
}

fn key() -> RasterPsdPlaneKey {
    RasterPsdPlaneKey {
        layer: 7,
        kind: RasterPsdPlaneKind::Rgba,
        rect: PsdRect { top: 0, left: 0, bottom: 1, right: 3 },
    }
}

#[test]
fn psd_plane_vectors_preserve_every_sample_across_limited_grants() {
    for line in include_str!("🔣️.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let kind = match fields[0] {
            "rgba" => RasterPsdPlaneKind::Rgba,
            "mask" => RasterPsdPlaneKind::Mask,
            _ => panic!("unknown plane"),
        };
        let corners: Vec<i32> = fields[2].split(',').map(|value| value.parse().unwrap()).collect();
        let rect = PsdRect { top: corners[0], left: corners[1], bottom: corners[2], right: corners[3] };
        let key = RasterPsdPlaneKey { layer: fields[1].parse().unwrap(), kind, rect };
        let expected: Vec<u8> = fields[3].as_bytes().chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect();
        let cap = expected.len();
        let mut plane = RasterPsdPlaneCollector::new(key, cap).unwrap();
        let mut actual = None;
        let denied = RetainedCloneGrant { maximum_capacity_bytes: cap - 1, ..grant() };
        assert_eq!(original_effect::with_effect(denied, 1, &mut actual, |effect| plane.reserve(effect)).unwrap().retained_capacity_bytes, 0);
        assert!(actual.is_none());
        assert_eq!(original_effect::with_effect(grant(), 1, &mut actual, |effect| plane.reserve(effect)).unwrap().retained_capacity_bytes, cap);
        assert_eq!(actual, Some(cap));
        let stride = kind.stride();
        let mut offset = 0;
        for count in fields[4].split(',').map(|value| value.parse::<usize>().unwrap()) {
            let bytes = &expected[offset * stride..];
            let short = RetainedCloneGrant { maximum_copy_bytes: count * stride, ..grant() };
            let receipt = original_effect::with_effect(short, 4096, &mut None, |effect| plane.append(key, offset, bytes, effect)).unwrap();
            assert_eq!(receipt.copied_items, count);
            assert_eq!(receipt.copied_bytes, count * stride);
            offset += count;
        }
        let pointer = plane.bytes.as_ptr();
        let short = RetainedCloneGrant { maximum_copy_bytes: size_of::<RasterPsdCollectedPlane>() - 1, ..grant() };
        assert!(original_effect::with_effect(short, 1, &mut None, |effect| plane.take(effect)).unwrap().is_none());
        assert_eq!(plane.bytes.as_ptr(), pointer);
        let (output, _) = original_effect::with_effect(grant(), 1, &mut None, |effect| plane.take(effect)).unwrap().unwrap();
        assert_eq!(output.bytes.as_ptr(), pointer);
        assert_eq!(output.key, key);
        assert_eq!(output.bytes, expected);
        assert!(original_effect::with_effect(grant(), 1, &mut None, |effect| plane.take(effect)).is_err());
    }
}

#[test]
fn psd_plane_refusals_do_not_advance_the_collector() {
    let key = key();
    let mut plane = RasterPsdPlaneCollector::new(key, 12).unwrap();
    original_effect::with_effect(grant(), 1, &mut None, |effect| plane.reserve(effect)).unwrap();
    for (incoming, offset, bytes) in [
        (RasterPsdPlaneKey { layer: 8, ..key }, 0, &[1, 2, 3, 4][..]),
        (RasterPsdPlaneKey { kind: RasterPsdPlaneKind::Mask, ..key }, 0, &[1, 2, 3, 4]),
        (RasterPsdPlaneKey { rect: PsdRect { right: 4, ..key.rect }, ..key }, 0, &[1, 2, 3, 4]),
        (key, 0, &[]),
        (key, 0, &[0; 16]),
        (key, 1, &[1, 2, 3, 4]),
        (key, 0, &[1, 2, 3]),
    ] {
        assert!(matches!(original_effect::with_effect(grant(), 4, &mut None, |effect| plane.append(incoming, offset, bytes, effect)), Err(RasterPsdPlaneError::Page)));
        assert_eq!(plane.samples(), 0);
    }
    let short = RetainedCloneGrant { maximum_depth: 1, ..grant() };
    assert_eq!(original_effect::with_effect(short, 1, &mut None, |effect| plane.append(key, 0, &[1, 2, 3, 4], effect)).unwrap().copied_items, 0);
    assert_eq!(original_effect::with_effect(grant(), 0, &mut None, |effect| plane.append(key, 0, &[1, 2, 3, 4], effect)).unwrap().copied_items, 0);
    assert_eq!(original_effect::with_effect(grant(), 1, &mut None, |effect| plane.append(key, 0, &[1, 2, 3, 4], effect)).unwrap().copied_items, 1);
    assert!(matches!(original_effect::with_effect(grant(), 1, &mut None, |effect| plane.take(effect)), Err(RasterPsdPlaneError::Incomplete)));
    plane.cancel();
    assert!(matches!(original_effect::with_effect(grant(), 1, &mut None, |effect| plane.append(key, 1, &[5, 6, 7, 8], effect)), Err(RasterPsdPlaneError::Stopped)));
    assert_eq!(plane.samples(), 1);
    let mut owner = Some(plane);
    let mut retirement = semio_framework_value::retained_clone::RetainedCloneClose::default();
    original_effect::with_effect(grant(), 4096, &mut None, |effect| retirement.begin_granted(&mut owner, effect)).result.unwrap();
    for _ in 0..32 {
        if retirement.is_empty() { break; }
        let step = original_effect::with_effect(grant(), 4096, &mut None, |effect| retirement.step_granted(256, effect));
        if let semio_framework_value::RetainedWorkPoll::Complete(receipt) = step {
            receipt.result.unwrap();
        }
    }
    assert!(owner.is_none() && retirement.is_empty(), "A cancelled partial plane must retire under the original grant");
}
