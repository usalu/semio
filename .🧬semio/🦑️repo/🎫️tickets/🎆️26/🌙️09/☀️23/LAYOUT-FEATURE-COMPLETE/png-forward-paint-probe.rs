
use semio_framework_pixels_png::png_decoding::{PngDecodeJob, PngDecodeLimits, PngRgbaRowWindow};
use semio_framework_pixels_png::png_encoding::PngRowEncoder;
use semio_framework_value::{RetainedCloneGrant, RetireOwned, paged::PagedBytes, retirement::controlled::ControlledRetirement};
use std::io::Write;
use std::num::NonZeroU32;

const GRANT: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 16 << 20,
    maximum_release_bytes: 1 << 20, maximum_depth: 64,
};

fn close<T: RetireOwned>(owner: T) {
    let mut owner = ControlledRetirement::retain(owner);
    for _ in 0..10_000 {
        if owner.terminal_is_empty() { return; }
        let poll = effect::with_effect(GRANT, 4096, &mut None, |effect| owner.step(8192, effect));
        assert!(effect::settled(poll).result.is_ok());
    }
    panic!("forward window custody did not retire");
}

fn main() {
    let folder = std::path::PathBuf::from(std::env::args_os().nth(1).unwrap());
    let input = std::fs::read(folder.join("forward-input.png")).unwrap();
    let mut owner = ControlledRetirement::retain(PagedBytes::<4096>::try_from_slice(&input).unwrap());
    let limits = PngDecodeLimits { max_pixels: 32, max_bytes: 4096, max_chunks: 64 };
    let (mut decoder, _) = effect::with_effect(GRANT, 4096, &mut None, |effect| PngDecodeJob::admit_paged_rows(&mut owner, limits, 24, effect)).unwrap().unwrap();
    assert!(owner.terminal_is_empty());

    let source = [6, 5];
    let trim = [5.6, 4.2];
    let forward = image_filter::ForwardSheet::new(trim, 1.0, source).unwrap();
    let mut window = PngRgbaRowWindow::new(source[0], source[1]).unwrap();
    while !window.is_ready() {
        effect::with_effect(GRANT, 4096, &mut None, |effect| window.advance_birth(effect)).unwrap();
    }
    let mut encoded = std::fs::File::create(folder.join("forward-output.png")).unwrap();
    let mut encoder = PngRowEncoder::new(source[0], source[1]).unwrap().with_pixels_per_metre(NonZeroU32::new(11811).unwrap());
    let mut page = Vec::with_capacity(PngRowEncoder::MAXIMUM_APPEND_BYTES);
    for y in 0..source[1] {
        let needed = forward.rows(y).unwrap();
        for _ in 0..10_000 {
            if window.contains_rows(needed.clone()) { break; }
            if window.row_demand(&decoder).is_some() {
                effect::with_effect(GRANT, 4096, &mut None, |effect| window.copy_ready_row(&mut decoder, effect)).unwrap();
            } else {
                effect::with_effect(GRANT, 4096, &mut None, |effect| decoder.advance(effect)).unwrap();
            }
        }
        assert!(window.contains_rows(needed));
        let mut pixels = [255; 24];
        for (x, pixel) in pixels.chunks_exact_mut(4).enumerate() {
            let paint = forward.sample(x as u32, y, |column, row| window.pixel(column, row)).unwrap();
            image_filter::source_over(pixel, paint);
            let [_, _, dx, dy] = image_filter::pixel_region(trim, x as u32, y);
            image_filter::paper_coverage(pixel, dx, dy);
        }
        if y + 1 == source[1] {
            for _ in 0..10_000 {
                if decoder.progress().done { break; }
                effect::with_effect(GRANT, 4096, &mut None, |effect| decoder.advance(effect)).unwrap();
            }
            assert!(decoder.progress().done);
        }
        while encoder.encode(&pixels, y, &mut page).unwrap() != 0 {
            encoded.write_all(&page).unwrap();
            page.clear();
        }
    }
    assert!(encoder.done());
    close(decoder);
    close(window);
    println!("Actual PNG decoder, row window, native samples and row encoder finished the full bounded witness.");
}
