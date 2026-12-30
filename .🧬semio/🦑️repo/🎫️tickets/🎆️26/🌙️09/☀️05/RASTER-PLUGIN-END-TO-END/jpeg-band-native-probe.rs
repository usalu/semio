//! 🧪️ Runs real funded JPEG band and whole decoders against the same source.
use jpeg_band_offline::{JpegDecodeInput, JpegDecodeJob};
use semio_framework_value::retained_clone::RetainedCloneGrant;
use std::path::Path;

#[path = "/Users/ueli/.l/raster/o/3f08/c/p/.cache/w/6fae2defda/🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod effect;

fn decode(data: &[u8], width: usize, denominator: usize, banded: bool, items: usize) -> Vec<u8> {
    let input = JpegDecodeInput { data: data.to_vec(), max_pixels: 16777216, max_bytes: 67108864, max_segments: 65536, max_working_bytes: 536870912 };
    let mut job = JpegDecodeJob::new(input).unwrap();
    job.reduce(denominator).unwrap();
    if banded { job.banded().unwrap(); }
    let mut output = Vec::new();
    let mut top = 0;
    for _ in 0..1_000_000 {
        let grant = RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: 1_048_576, maximum_capacity_bytes: job.next_capacity_byte_demand(), maximum_release_bytes: 0, maximum_depth: 64 };
        let (progress, receipt) = effect::with_effect(grant, 1 << 40, &mut None, |effect| job.advance(effect)).unwrap();
        assert!(receipt.fits(grant));
        if let Some((at, pixels)) = job.band() {
            assert_eq!(at, top);
            top += pixels.len() / 4 / width.div_ceil(denominator);
            output.extend_from_slice(pixels);
            job.resume().unwrap();
        } else if progress.done {
            return if banded { output } else { job.result().unwrap().pixels.clone() };
        } else {
            assert!(receipt.copied_items > 0);
        }
    }
    panic!("JPEG did not finish")
}
fn check_denial_and_cancel(data: &[u8]) {
    let input = JpegDecodeInput { data: data.to_vec(), max_pixels: 16777216, max_bytes: 67108864, max_segments: 65536, max_working_bytes: 536870912 };
    let mut job = JpegDecodeJob::new(input).unwrap();
    job.banded().unwrap();
    let grant = RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 0 };
    let (progress, receipt) = effect::with_effect(grant, 1 << 40, &mut None, |effect| job.advance(effect)).unwrap();
    assert!(receipt.fits(grant));
    assert_eq!(progress.work, 0);
    assert!(job.band().is_none());
    assert!(job.resume().is_err());
    job.cancel();
    assert!(effect::with_effect(grant, 1 << 40, &mut None, |effect| job.advance(effect)).is_err());
}
fn main() {
    let root = Path::new(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/jpeg-band-draft");
    for (index, (width, tolerance)) in [(23usize, 48u8), (17, 3), (20, 2), (31, 48)].into_iter().enumerate() {
        let data = std::fs::read(root.join(format!("{index}.jpeg"))).unwrap();
        let oracle = std::fs::read(root.join(format!("{index}.rgba"))).unwrap();
        check_denial_and_cancel(&data);
        for denominator in [1, 2, 8] {
            let whole = decode(&data, width, denominator, false, 4096);
            let banded = decode(&data, width, denominator, true, 4096);
            assert_eq!(banded, whole);
            assert_eq!(decode(&data, width, denominator, true, 1), whole);
            if denominator == 1 {
                assert_eq!(banded.len(), oracle.len());
                assert!(banded.iter().zip(&oracle).all(|(a, b)| a.abs_diff(*b) <= tolerance));
            }
        }
        println!("Passed JPEG fixture {index}");
    }
}
