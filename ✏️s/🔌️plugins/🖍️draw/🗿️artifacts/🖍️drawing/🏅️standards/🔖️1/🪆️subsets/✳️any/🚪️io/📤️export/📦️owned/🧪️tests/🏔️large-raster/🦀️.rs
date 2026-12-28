//! 🏔️ A 3840 x 2160 PNG: the up-front bound of the contiguous writer exceeds the download limit, the row writer stays within
//! it because only written bytes count.
use crate::owned::codec::{RasterCodec, RASTER_SLICE_BYTES};
use crate::owned::RAW_OUTPUT_LIMIT;
use semio_framework_pixels::{png_encoding::PngEncodeJob, RasterImage};
use semio_s_artifact_draw_drawing_geometry::export_runs::raster_fits;

const WIDTH: u32 = 3840;
const HEIGHT: u32 = 2160;

#[test]
fn the_contiguous_writer_refuses_4k_under_the_download_limit() {
    let image = RasterImage::new(WIDTH, HEIGHT);
    assert!(PngEncodeJob::<RasterImage>::birth_demand(&image, RAW_OUTPUT_LIMIT).is_err());
}

#[test]
fn the_row_writer_accepts_4k_and_counts_written_bytes() {
    assert!(raster_fits("png", u64::from(WIDTH), u64::from(HEIGHT)));
    let mut pixels = RasterImage::new(WIDTH, HEIGHT).pixels;
    for (at, pixel) in pixels.chunks_exact_mut(4).enumerate() {
        pixel.copy_from_slice(&[(at % WIDTH as usize / 480 * 32) as u8, (at / WIDTH as usize / 270 * 32) as u8, 128, 255]);
    }
    let mut job = RasterCodec::new("png", WIDTH, HEIGHT, 90, false).unwrap();
    let (mut file, mut staging) = (Vec::new(), Vec::with_capacity(RASTER_SLICE_BYTES));
    loop {
        staging.clear();
        let done = job.advance(&pixels, 0, &mut staging, RAW_OUTPUT_LIMIT).unwrap();
        file.extend_from_slice(&staging);
        assert!(file.len() <= RAW_OUTPUT_LIMIT);
        if done {
            break;
        }
    }
    let mut reader = png::Decoder::new(std::io::Cursor::new(&file)).read_info().unwrap();
    let mut decoded = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut decoded).unwrap();
    assert_eq!((info.width, info.height), (WIDTH, HEIGHT));
    assert!(decoded[..info.buffer_size()] == pixels[..]);
}
