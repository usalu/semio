use crate::editor::remodeling::engine::step_ceiling;
use super::*;

fn compressed_rope(bytes: &[u8], max_bytes: usize) -> CompressedChunkRope {
    let mut rope = CompressedChunkRope::default();
    for chunk in bytes.chunks(3_072) {
        rope.push(chunk.to_vec(), max_bytes).expect("bounded compressed fixture");
    }
    rope
}

fn jpeg_access_evidence_accepts(input_len: usize, metrics: CompressedRopeReadMetrics) -> bool {
    metrics.random_byte_reads > 0 && metrics.largest_random_read == 1 && metrics.sequential_bytes == 0 && input_len.checked_mul(2).is_some_and(|second_full_pass| metrics.random_byte_reads < second_full_pass)
}

fn jpeg_fixture_access_ceiling(bytes: &[u8]) -> Option<usize> {
    let baseline_frame = bytes.windows(2).position(|window| window == [0xff, 0xc0])?;
    let probed_positions = baseline_frame.checked_add(1)?;
    let header_reread_allowance = probed_positions.checked_mul(2)?.checked_add(4)?;
    bytes.len().checked_add(header_reread_allowance)
}

fn lcg_next(state: &mut u32) -> f32 {
    *state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*state >> 8) as f32 / 16_777_216.0
}

fn lcg_image(width: u32, height: u32, seed: u32) -> ImageGray {
    let mut img = ImageGray::new(width, height);
    let mut state = seed;
    for value in img.data.iter_mut() {
        *value = lcg_next(&mut state);
    }
    img
}

fn smooth_image(width: u32, height: u32) -> ImageGray {
    let mut img = ImageGray::new(width, height);
    for y in 0..height {
        for x in 0..width {
            img.set(x, y, 0.5 + 0.25 * (x as f32 * 0.23).sin() + 0.2 * (y as f32 * 0.17).cos());
        }
    }
    img
}

fn mean_and_variance(img: &ImageGray) -> (f64, f64) {
    let n = img.data.len() as f64;
    let mean = img.data.iter().map(|&v| f64::from(v)).sum::<f64>() / n;
    let variance = img.data.iter().map(|&v| (f64::from(v) - mean).powi(2)).sum::<f64>() / n;
    (mean, variance)
}

fn invert3(h: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let det = h[0][0] * (h[1][1] * h[2][2] - h[1][2] * h[2][1]) - h[0][1] * (h[1][0] * h[2][2] - h[1][2] * h[2][0]) + h[0][2] * (h[1][0] * h[2][1] - h[1][1] * h[2][0]);
    let inv_det = 1.0 / det;
    [
        [(h[1][1] * h[2][2] - h[1][2] * h[2][1]) * inv_det, (h[0][2] * h[2][1] - h[0][1] * h[2][2]) * inv_det, (h[0][1] * h[1][2] - h[0][2] * h[1][1]) * inv_det],
        [(h[1][2] * h[2][0] - h[1][0] * h[2][2]) * inv_det, (h[0][0] * h[2][2] - h[0][2] * h[2][0]) * inv_det, (h[0][2] * h[1][0] - h[0][0] * h[1][2]) * inv_det],
        [(h[1][0] * h[2][1] - h[1][1] * h[2][0]) * inv_det, (h[0][1] * h[2][0] - h[0][0] * h[2][1]) * inv_det, (h[0][0] * h[1][1] - h[0][1] * h[1][0]) * inv_det],
    ]
}

#[test]
fn luma_conversion_matches_bt601_weights() {
    let mut rgba = ImageRgba8::new(3, 1);
    rgba.data.copy_from_slice(&[255, 0, 0, 255, 255, 255, 255, 255, 10, 20, 30, 255]);
    let gray = ImageGray::from_rgba8_luma(&rgba);
    assert!((gray.get(0, 0) - 0.299).abs() < 1e-4);
    assert!((gray.get(1, 0) - 1.0).abs() < 1e-4);
    let expected = (0.299 * 10.0 + 0.587 * 20.0 + 0.114 * 30.0) / 255.0;
    assert!((gray.get(2, 0) - expected).abs() < 1e-6);
}

#[test]
fn gray_sample_bilinear_interpolates_between_pixels() {
    let mut img = ImageGray::new(2, 2);
    img.data.copy_from_slice(&[0.0, 1.0, 0.0, 1.0]);
    assert!((img.sample(0.5, 0.5) - 0.5).abs() < 1e-6);
    assert!((img.sample(-5.0, -5.0) - 0.0).abs() < 1e-6);
    assert!((img.sample(10.0, 10.0) - 1.0).abs() < 1e-6);
}

#[test]
fn rgba_sample_rgb_normalizes_and_interpolates() {
    let mut img = ImageRgba8::new(2, 1);
    img.data.copy_from_slice(&[0, 0, 0, 255, 255, 102, 0, 255]);
    let mid = img.sample_rgb(0.5, 0.0);
    assert!((mid[0] - 0.5).abs() < 1e-4);
    assert!((mid[1] - 0.2).abs() < 1e-4);
    assert!(mid[2].abs() < 1e-6);
}

#[test]
fn png_rgba_round_trip_is_lossless() {
    let mut img = ImageRgba8::new(4, 3);
    for (i, value) in img.data.iter_mut().enumerate() {
        *value = (i * 17 % 251) as u8;
    }
    let bytes = encode_png(&img).expect("encode succeeds");
    let decoded = decode_png(&bytes).expect("decode succeeds");
    assert_eq!(decoded, img);
}

#[test]
fn png_gray16_encode_decodes_back_losslessly() {
    let data: Vec<u16> = vec![0, 1, 500, 40_000, 65_535, 12_345];
    let bytes = encode_png_gray16(&data, 3, 2).expect("encode succeeds");
    let mut decoder = png::Decoder::new(bytes.as_slice());
    decoder.set_transformations(png::Transformations::IDENTITY);
    let mut reader = decoder.read_info().expect("readable png");
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("decodable frame");
    assert_eq!(info.bit_depth, png::BitDepth::Sixteen);
    assert_eq!(info.color_type, png::ColorType::Grayscale);
    let decoded: Vec<u16> = buf[..info.buffer_size()].as_chunks::<2>().0.iter().map(|&pair| u16::from_be_bytes(pair)).collect();
    assert_eq!(decoded, data);
}

#[test]
fn png_codec_rejects_dimension_mismatch() {
    let img = ImageRgba8 { width: 2, height: 2, data: vec![0; 3] };
    assert_eq!(encode_png(&img), Err(ImageError::Dimensions));
    assert_eq!(encode_png_gray16(&[1, 2, 3], 2, 2), Err(ImageError::Dimensions));
    assert!(matches!(decode_png(&[1, 2, 3]), Err(ImageError::Decode(_))));
}

#[test]
fn gaussian_blur_preserves_mean_and_reduces_variance() {
    let img = lcg_image(32, 32, 7);
    let blurred = gaussian_blur(&img, 1.5);
    let (mean_before, var_before) = mean_and_variance(&img);
    let (mean_after, var_after) = mean_and_variance(&blurred);
    assert!((mean_before - mean_after).abs() < 1e-4);
    assert!(var_after < var_before);
}

#[test]
fn box_blur_integral_matches_brute_force_average() {
    let img = lcg_image(9, 7, 21);
    let blurred = box_blur_integral(&img, 2);
    for y in 0..7u32 {
        for x in 0..9u32 {
            let (x0, x1) = (x.saturating_sub(2), (x + 3).min(9));
            let (y0, y1) = (y.saturating_sub(2), (y + 3).min(7));
            let mut total = 0.0f64;
            for sy in y0..y1 {
                for sx in x0..x1 {
                    total += f64::from(img.get(sx, sy));
                }
            }
            let expected = total / f64::from((x1 - x0) * (y1 - y0));
            assert!((f64::from(blurred.get(x, y)) - expected).abs() < 1e-5);
        }
    }
}

#[test]
fn integral_image_rect_sums_match_brute_force() {
    let img = lcg_image(16, 16, 42);
    let integral = IntegralImage::build(&img);
    for &(x0, y0, x1, y1) in &[(0u32, 0u32, 16u32, 16u32), (2, 3, 10, 11), (5, 5, 6, 6), (0, 7, 16, 8), (4, 0, 5, 16)] {
        let mut brute_sum = 0.0f64;
        let mut brute_sq = 0.0f64;
        for y in y0..y1 {
            for x in x0..x1 {
                let v = f64::from(img.get(x, y));
                brute_sum += v;
                brute_sq += v * v;
            }
        }
        assert!((integral.rect_sum(x0, y0, x1, y1) - brute_sum).abs() < 1e-8);
        assert!((integral.rect_sq_sum(x0, y0, x1, y1) - brute_sq).abs() < 1e-8);
    }
}

#[test]
fn downsample_half_averages_two_by_two_blocks() {
    let mut img = ImageGray::new(4, 2);
    img.data.copy_from_slice(&[0.0, 1.0, 0.2, 0.4, 1.0, 0.0, 0.6, 0.8]);
    let half = downsample_half(&img);
    assert_eq!((half.width, half.height), (2, 1));
    assert!((half.get(0, 0) - 0.5).abs() < 1e-6);
    assert!((half.get(1, 0) - 0.5).abs() < 1e-6);
}

#[test]
fn scharr_gradients_recover_ramp_slopes() {
    let mut img = ImageGray::new(8, 8);
    for y in 0..8 {
        for x in 0..8 {
            img.set(x, y, 0.03 * x as f32 + 0.07 * y as f32);
        }
    }
    let g = scharr_gradients(&img);
    let idx = (3 * 8 + 3) as usize;
    assert!((g.gx[idx] - 0.03).abs() < 1e-5);
    assert!((g.gy[idx] - 0.07).abs() < 1e-5);
    let (magnitude, orientation) = gradient_magnitude_orientation(&g);
    assert!((magnitude[idx] - (0.03f32 * 0.03 + 0.07 * 0.07).sqrt()).abs() < 1e-5);
    assert!((orientation[idx] - 0.07f32.atan2(0.03)).abs() < 1e-4);
}

#[test]
fn build_pyramid_halves_resolution_per_level() {
    let img = lcg_image(64, 48, 3);
    let pyramid = build_pyramid(&img, 4);
    assert_eq!(pyramid.levels.len(), 4);
    assert_eq!(pyramid.scale, 0.5);
    assert_eq!((pyramid.levels[0].width, pyramid.levels[0].height), (64, 48));
    assert_eq!((pyramid.levels[1].width, pyramid.levels[1].height), (32, 24));
    assert_eq!((pyramid.levels[3].width, pyramid.levels[3].height), (8, 6));
    assert_eq!(pyramid.levels[0], img);
}

#[test]
fn zncc_is_invariant_to_gain_and_bias_and_flips_sign() {
    let img = lcg_image(16, 16, 99);
    let a = extract_patch(&img, 8.0, 8.0, 3, 0.0);
    let gained = Patch { radius: 3, data: a.data.iter().map(|&v| v * 1.7 + 0.2).collect() };
    let negated = Patch { radius: 3, data: a.data.iter().map(|&v| -v).collect() };
    assert!((zncc(&a, &gained) - 1.0).abs() < 1e-4);
    assert!((zncc(&a, &negated) + 1.0).abs() < 1e-4);
    let flat = Patch { radius: 3, data: vec![0.5; a.data.len()] };
    assert_eq!(zncc(&a, &flat), 0.0);
    let nearly_flat = Patch { radius: 3, data: a.data.iter().map(|&v| 0.137 + v * 1e-5).collect() };
    assert_eq!(zncc(&nearly_flat, &a), 0.0);
    assert_eq!(zncc(&a, &nearly_flat), 0.0);
    assert_eq!(ssd(&a, &a), 0.0);
    assert!(ssd(&a, &gained) > 0.0);
}

#[test]
fn extract_patch_quarter_turn_matches_transpose_relation() {
    let img = smooth_image(32, 32);
    let radius = 3u32;
    let side = (2 * radius + 1) as usize;
    let straight = extract_patch(&img, 15.0, 14.0, radius, 0.0);
    let rotated = extract_patch(&img, 15.0, 14.0, radius, std::f32::consts::FRAC_PI_2);
    for row in 0..side {
        for col in 0..side {
            let expected = straight.data[col * side + (side - 1 - row)];
            assert!((rotated.data[row * side + col] - expected).abs() < 1e-3);
        }
    }
}

#[test]
fn census_transform_and_hamming_behave_on_known_pattern() {
    let mut img = ImageGray::new(5, 5);
    for (i, value) in img.data.iter_mut().enumerate() {
        *value = i as f32 / 25.0;
    }
    let codes = census_transform(&img, 1);
    assert_eq!(codes[2 * 5 + 2], 0b1111);
    assert_eq!(codes[0], 0);
    assert_eq!(hamming_cost_census(0b1011, 0b0010), 2);
    assert_eq!(hamming_cost_census(u64::MAX, 0), 64);
}

#[test]
fn warp_affine_identity_returns_original() {
    let img = lcg_image(16, 16, 5);
    let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let warped = warp_affine(&img, &identity, 16, 16);
    for (&out, &original) in warped.data.iter().zip(img.data.iter()) {
        assert!((out - original).abs() < 1e-6);
    }
}

#[test]
fn warp_homography_inverse_round_trips_away_from_borders() {
    let img = smooth_image(48, 48);
    let h = [[1.0, 0.03, 1.5], [0.02, 1.0, -1.0], [2e-4, 1e-4, 1.0]];
    let h_inv = invert3(&h);
    let forward = warp_homography(&img, &h, 48, 48);
    let round = warp_homography(&forward, &h_inv, 48, 48);
    let margin = 8u32;
    let mut total = 0.0f64;
    let mut count = 0u32;
    for y in margin..(48 - margin) {
        for x in margin..(48 - margin) {
            total += f64::from((round.get(x, y) - img.get(x, y)).abs());
            count += 1;
        }
    }
    assert!(total / f64::from(count) < 2e-2);
}

#[test]
fn remap_identity_returns_original() {
    let img = lcg_image(12, 10, 11);
    let mut map_x = vec![0.0f32; 120];
    let mut map_y = vec![0.0f32; 120];
    for y in 0..10u32 {
        for x in 0..12u32 {
            map_x[(y * 12 + x) as usize] = x as f32;
            map_y[(y * 12 + x) as usize] = y as f32;
        }
    }
    let out = remap(&img, &map_x, &map_y, 12, 10);
    assert_eq!(out, img);
}

#[test]
fn non_max_suppression_keeps_planted_peaks_sorted() {
    let mut scores = vec![0.0f32; 81];
    scores[3 * 9 + 4] = 1.0;
    scores[3 * 9 + 5] = 0.9;
    scores[9 + 1] = 0.5;
    let peaks = non_max_suppression(&scores, 9, 9, 2, 0.1);
    assert_eq!(peaks, vec![(4, 3, 1.0), (1, 1, 0.5)]);
    assert!(non_max_suppression(&scores, 9, 9, 2, 2.0).is_empty());
}

fn gradient_rgba8(width: u32, height: u32) -> ImageRgba8 {
    let mut img = ImageRgba8::new(width, height);
    for y in 0..height {
        for x in 0..width {
            let idx = ((y * width + x) * 4) as usize;
            img.data[idx] = (x * 255 / width.max(1)) as u8;
            img.data[idx + 1] = (y * 255 / height.max(1)) as u8;
            img.data[idx + 2] = (((x + y) * 255) / (width + height).max(1)) as u8;
            img.data[idx + 3] = 255;
        }
    }
    img
}

fn checkerboard_rgba8(width: u32, height: u32, cell: u32) -> ImageRgba8 {
    let mut img = ImageRgba8::new(width, height);
    for y in 0..height {
        for x in 0..width {
            let idx = ((y * width + x) * 4) as usize;
            let on = ((x / cell.max(1)) + (y / cell.max(1))).is_multiple_of(2);
            let v = if on { 235 } else { 20 };
            img.data[idx] = v;
            img.data[idx + 1] = v;
            img.data[idx + 2] = v;
            img.data[idx + 3] = 255;
        }
    }
    img
}

fn flat_rgba8(width: u32, height: u32, rgb: [u8; 3]) -> ImageRgba8 {
    let mut img = ImageRgba8::new(width, height);
    for px in img.data.as_chunks_mut::<4>().0.iter_mut() {
        *px = [rgb[0], rgb[1], rgb[2], 255];
    }
    img
}

fn psnr_rgba8(a: &ImageRgba8, b: &ImageRgba8) -> f64 {
    let mse = a.data.iter().zip(b.data.iter()).map(|(&x, &y)| (f64::from(x) - f64::from(y)).powi(2)).sum::<f64>() / a.data.len() as f64;
    if mse <= 0.0 {
        f64::INFINITY
    } else {
        20.0 * 255.0f64.log10() - 10.0 * mse.log10()
    }
}

#[test]
fn a_transparent_image_encodes_with_its_stored_colors() {
    let mut image = ImageRgba8::new(16, 16);
    image.data.chunks_exact_mut(4).for_each(|pixel| pixel.copy_from_slice(&[200, 200, 200, 0]));
    let decoded = decode_jpeg(&encode_jpeg(&image, 100)).expect("decode succeeds");
    let pixel = decoded.get_rgba(8, 8);
    assert_eq!(pixel[3], 255);
    assert!(pixel[..3].iter().all(|channel| channel.abs_diff(200) <= 2), "{pixel:?}");
}

#[test]
fn jpeg_round_trip_gradient_meets_psnr_floor() {
    let img = gradient_rgba8(64, 48);
    let bytes = encode_jpeg(&img, 90);
    let decoded = decode_jpeg(&bytes).expect("decode succeeds");
    assert_eq!((decoded.width, decoded.height), (img.width, img.height));
    assert!(psnr_rgba8(&img, &decoded) > 35.0);
}

#[test]
fn jpeg_round_trip_checkerboard_meets_psnr_floor() {
    let img = checkerboard_rgba8(64, 32, 6);
    let bytes = encode_jpeg(&img, 90);
    let decoded = decode_jpeg(&bytes).expect("decode succeeds");
    assert_eq!((decoded.width, decoded.height), (img.width, img.height));
    assert!(psnr_rgba8(&img, &decoded) > 35.0);
}

#[test]
fn jpeg_flat_color_round_trips_with_near_zero_error() {
    let img = flat_rgba8(32, 32, [200, 100, 50]);
    let bytes = encode_jpeg(&img, 90);
    let decoded = decode_jpeg(&bytes).expect("decode succeeds");
    assert_eq!((decoded.width, decoded.height), (img.width, img.height));
    assert!(psnr_rgba8(&img, &decoded) > 45.0);
}

#[test]
fn jpeg_higher_quality_yields_lower_error() {
    let img = gradient_rgba8(48, 48);
    let psnr_high = psnr_rgba8(&img, &decode_jpeg(&encode_jpeg(&img, 100)).expect("decode succeeds"));
    let psnr_low = psnr_rgba8(&img, &decode_jpeg(&encode_jpeg(&img, 10)).expect("decode succeeds"));
    assert!(psnr_high > psnr_low);
}

#[test]
fn jpeg_decode_never_panics_on_truncated_input() {
    let img = gradient_rgba8(32, 32);
    let bytes = encode_jpeg(&img, 80);
    for cut in [0usize, 1, 2, 4, 10, bytes.len() / 4, bytes.len() / 2, (3 * bytes.len()) / 4, bytes.len() - 5, bytes.len() - 1] {
        let result = decode_jpeg(&bytes[..cut]);
        assert!(result.is_err(), "truncation at {cut} bytes should error, not decode");
    }
}

#[test]
fn jpeg_single_mcu_cosine_pattern_recovers_within_quantization_error() {
    let mut img = ImageRgba8::new(16, 16);
    for y in 0..16u32 {
        for x in 0..16u32 {
            let idx = ((y * 16 + x) * 4) as usize;
            let value = (128.0 + 60.0 * (x as f32 * std::f32::consts::PI / 8.0).cos()).round().clamp(0.0, 255.0) as u8;
            img.data[idx] = value;
            img.data[idx + 1] = value;
            img.data[idx + 2] = value;
            img.data[idx + 3] = 255;
        }
    }
    let bytes = encode_jpeg(&img, 95);
    let decoded = decode_jpeg(&bytes).expect("decode succeeds");
    assert_eq!((decoded.width, decoded.height), (16, 16));
    let mut max_abs_error = 0i32;
    for (&expected, &actual) in img.data.iter().zip(decoded.data.iter()) {
        max_abs_error = max_abs_error.max((i32::from(expected) - i32::from(actual)).abs());
    }
    assert!(max_abs_error < 20, "max abs error {max_abs_error} exceeds quantization tolerance");
}

#[test]
fn jpeg_lossless_marker_is_unsupported() {
    let bytes = [0xFFu8, 0xD8, 0xFF, 0xC3, 0x00, 0x0B, 0x08, 0x00, 0x10, 0x00, 0x10, 0x03, 0x01, 0x22, 0x00, 0x02, 0x11, 0x01];
    assert!(matches!(decode_jpeg(&bytes), Err(ImageError::UnsupportedJpeg(_))));
}

/// 📈️ The progressive files of the shared JPEG decoder decode through the remodel image path too.
#[test]
fn progressive_jpeg_decodes_like_its_baseline_twin() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🚪️io/🧪️tests/🧫️fixtures/📈️progressive/🔣️.json")).expect("fixture");
    let bytes = |value: &serde_json::Value| {
        let hex = value.as_str().expect("hex");
        (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex byte")).collect::<Vec<u8>>()
    };
    for case in fixture["cases"].as_array().expect("cases") {
        let progressive = decode_jpeg(&bytes(&case["progressive"])).expect("progressive");
        assert_eq!(progressive.data, decode_jpeg(&bytes(&case["baseline"])).expect("baseline").data, "{}", case["name"]);
    }
}

#[test]
fn jpeg_decode_rejects_missing_soi() {
    assert!(matches!(decode_jpeg(&[0x00, 0x01, 0x02]), Err(ImageError::Decode(_))));
    assert!(matches!(decode_jpeg(&[]), Err(ImageError::Decode(_))));
}

#[test]
fn production_png_decoder_worker_steps_are_scanline_bounded() {
    let (width, height) = (512, 512);
    let pixels = vec![127; width as usize * height as usize * 4];
    let mut encoded = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut encoded, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("PNG header");
        writer.write_image_data(&pixels).expect("PNG fixture");
    }
    let rope = compressed_rope(&encoded, 1_114_112);
    assert!(rope.leaf_lengths().iter().all(|length| *length <= COMPRESSED_ROPE_LEAF_BYTES));
    let observed_reads = rope.clone();
    let image = std::thread::spawn(move || {
        let mut decoder = BoundedStillDecoder::new("image/png", rope);
        loop {
            let started = std::time::Instant::now();
            let progress = decoder.advance();
            step_ceiling::admit_step(started.elapsed(), format_args!("bounded PNG worker step exceeded 8 ms"));
            match progress {
                BoundedDecodeProgress::Working => {}
                BoundedDecodeProgress::Complete(image) => break image,
                BoundedDecodeProgress::Failed(error) => panic!("bounded PNG decode failed: {error}"),
            }
        }
    })
    .join()
    .expect("PNG worker");
    assert_eq!((image.width, image.height), (width, height));
    assert_eq!(image.data.len(), pixels.len());
    let metrics = observed_reads.read_metrics();
    assert!(metrics.sequential_reads > 0 && metrics.sequential_reads <= encoded.len().saturating_add(2));
    assert!(metrics.sequential_bytes > 0 && metrics.sequential_bytes <= encoded.len(), "PNG decoding must never reread the complete input");
    assert!(metrics.largest_sequential_read <= COMPRESSED_ROPE_LEAF_BYTES, "PNG decoding must keep every source read within one leaf");
    assert!(metrics.random_byte_reads > 0 && metrics.random_byte_reads <= encoded.len().min(32), "PNG admission random probes stay within an input-derived header bound");
    assert_eq!(metrics.largest_random_read, 1);
}

#[test]
fn maximum_admitted_png_scanline_stays_below_the_worker_ceiling() {
    let (width, height) = (MAX_PNG_ROW_PIXELS, 64);
    let mut pixels = vec![0; width as usize * height as usize * 4];
    for index in 0..width as usize * height as usize {
        let value = ((index * 131) ^ (index / width as usize * 197)) as u8;
        pixels[index * 4..index * 4 + 4].copy_from_slice(&[value, value.rotate_left(3), !value, 255]);
    }
    let mut encoded = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut encoded, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().expect("PNG header").write_image_data(&pixels).expect("PNG fixture");
    }
    assert!(encoded.len() <= 1_114_112, "maximum accepted PNG fixture must fit the production input envelope");
    let mut decoder = BoundedStillDecoder::new("image/png", compressed_rope(&encoded, 1_114_112));
    loop {
        let started = std::time::Instant::now();
        let progress = decoder.advance();
        step_ceiling::admit_step(started.elapsed(), format_args!("maximum PNG scanline worker step exceeded 8 ms"));
        match progress {
            BoundedDecodeProgress::Working => {}
            BoundedDecodeProgress::Complete(image) => {
                assert_eq!((image.width, image.height), (width, height));
                break;
            }
            BoundedDecodeProgress::Failed(error) => panic!("maximum-row PNG failed: {error}"),
        }
    }

    let mut oversized = encoded;
    oversized[20..24].copy_from_slice(&(u32::try_from(MAX_STILL_PIXELS).expect("fits") / width + 1).to_be_bytes());
    let mut decoder = BoundedStillDecoder::new("image/png", compressed_rope(&oversized, 1_114_112));
    loop {
        let started = std::time::Instant::now();
        let progress = decoder.advance();
        step_ceiling::admit_step(started.elapsed(), format_args!("oversized PNG admission step exceeded 8 ms"));
        match progress {
            BoundedDecodeProgress::Working => {}
            BoundedDecodeProgress::Failed(_) => break,
            BoundedDecodeProgress::Complete(_) => panic!("oversized PNG must not allocate or decode a full output"),
        }
    }
}

#[test]
fn oversized_jpeg_is_rejected_without_an_unbounded_codec_step() {
    let bytes = vec![0; MAX_JPEG_COMPRESSED_BYTES + 1];
    let mut decoder = BoundedStillDecoder::new("image/jpeg", compressed_rope(&bytes, MAX_JPEG_COMPRESSED_BYTES + 1));
    loop {
        let started = std::time::Instant::now();
        let progress = decoder.advance();
        step_ceiling::admit_step(started.elapsed(), format_args!("bounded JPEG admission step exceeded 8 ms"));
        match progress {
            BoundedDecodeProgress::Working => {}
            BoundedDecodeProgress::Failed(_) => break,
            BoundedDecodeProgress::Complete(_) => panic!("oversized JPEG must not enter the completion-only codec"),
        }
    }
}

#[test]
fn jpeg_frame_admission_ignores_marker_bytes_inside_app_segment() {
    let hex = include_str!("../🧫️fixtures/📥️app-marker.hex").trim();
    let bytes: Vec<_> = (0..hex.len()).step_by(2).map(|index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap()).collect();
    let rope = compressed_rope(&bytes, MAX_JPEG_COMPRESSED_BYTES);
    use semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::{JpgError, JpgStepDecoder};
    assert!(matches!(JpgStepDecoder::with_pixel_limit(&rope, 63), Err(JpgError::Malformed(message)) if message.contains("63-pixel")));
    let mut decoder = BoundedStillDecoder::new("image/jpeg", rope);
    for _ in 0..64 {
        match decoder.advance() {
            BoundedDecodeProgress::Working => {}
            BoundedDecodeProgress::Complete(image) => {
                assert_eq!((image.width, image.height), (8, 8));
                assert_eq!(image.data, [128, 128, 128, 255].repeat(64));
                return;
            }
            BoundedDecodeProgress::Failed(error) => panic!("metadata altered JPEG frame admission: {error}"),
        }
    }
    panic!("the JPEG fixture did not settle");
}

#[test]
fn admitted_jpeg_reads_the_chunk_rope_without_a_join_allocation() {
    let bytes = encode_jpeg(&checkerboard_rgba8(64, 64, 4), 90);
    assert!(!bytes.windows(2).any(|window| window == [0xff, 0xdd]), "real JPEG fixture must retain the owned decoder's monotone no-restart source path");
    let rope = compressed_rope(&bytes, MAX_JPEG_COMPRESSED_BYTES);
    assert!(rope.leaf_lengths().iter().all(|length| *length <= COMPRESSED_ROPE_LEAF_BYTES));
    let observed_reads = rope.clone();
    let mut decoder = BoundedStillDecoder::new("image/jpeg", rope);
    loop {
        match decoder.advance() {
            BoundedDecodeProgress::Working => {}
            BoundedDecodeProgress::Complete(image) => {
                assert_eq!((image.width, image.height), (64, 64));
                break;
            }
            BoundedDecodeProgress::Failed(error) => panic!("bounded JPEG decode failed: {error}"),
        }
    }
    let metrics = observed_reads.read_metrics();
    let fixture_ceiling = jpeg_fixture_access_ceiling(&bytes).expect("real baseline JPEG fixture has a checked source-access ceiling");
    let duplicate_pass = bytes.len().checked_mul(2).expect("bounded JPEG fixture supports a checked duplicate-pass ceiling");
    assert!(fixture_ceiling < duplicate_pass, "the decoder's header reread allowance must exclude a second complete pass");
    assert!(metrics.random_byte_reads <= fixture_ceiling, "JPEG source accesses exceed the decoder's read ceiling");
    assert!(jpeg_access_evidence_accepts(bytes.len(), metrics), "JPEG evidence must be strict, overflow-safe, one-byte-unit, and below a second complete input pass");
}

#[test]
fn jpeg_access_evidence_rejects_a_simulated_second_complete_pass() {
    let metrics = |random_byte_reads, largest_random_read| CompressedRopeReadMetrics { random_byte_reads, largest_random_read, ..Default::default() };
    assert!(!jpeg_access_evidence_accepts(0, metrics(0, 0)));
    assert!(jpeg_access_evidence_accepts(1, metrics(1, 1)));
    assert!(!jpeg_access_evidence_accepts(1, metrics(2, 1)));
    assert!(!jpeg_access_evidence_accepts(usize::MAX, metrics(1, 1)), "checked multiplication must reject an unrepresentable ceiling");
    let input_len = 4_096usize;
    let second_complete_pass = input_len.checked_mul(2).expect("bounded negative instrumentation fixture");
    assert!(!jpeg_access_evidence_accepts(input_len, metrics(second_complete_pass, 1)), "a simulated second complete input pass must fail the evidence predicate");
    assert!(!jpeg_access_evidence_accepts(input_len, metrics(input_len, 2)), "a multi-byte random access unit must fail the one-byte evidence predicate");
}

#[test]
fn accepted_worst_envelope_jpeg_and_malformed_entropy_steps_are_timed() {
    let (width, height) = (512u32, 512u32);
    let mut pixels = vec![0; width as usize * height as usize * 4];
    for index in 0..width as usize * height as usize {
        let value = (((index % width as usize) / 16 + (index / width as usize) / 16) % 2 * 223) as u8;
        pixels[index * 4..index * 4 + 4].copy_from_slice(&[value, 255 - value, value.rotate_left(2), 255]);
    }
    let encoded = encode_jpeg(&ImageRgba8 { width, height, data: pixels }, 85);
    assert!(encoded.len() <= MAX_JPEG_COMPRESSED_BYTES);
    let chunks = compressed_rope(&encoded, MAX_JPEG_COMPRESSED_BYTES);
    std::thread::spawn(move || {
        let mut decoder = BoundedStillDecoder::new("image/jpeg", chunks);
        loop {
            let started = std::time::Instant::now();
            let progress = decoder.advance();
            step_ceiling::admit_step(started.elapsed(), format_args!("accepted JPEG worker step exceeded 8 ms in this build profile"));
            match progress {
                BoundedDecodeProgress::Working => {}
                BoundedDecodeProgress::Complete(image) => {
                    assert_eq!((image.width, image.height), (width, height));
                    break;
                }
                BoundedDecodeProgress::Failed(error) => panic!("accepted JPEG failed: {error}"),
            }
        }
    })
    .join()
    .expect("JPEG worker");

    let mut malformed = vec![0; 32_768];
    malformed[..13].copy_from_slice(&[0xff, 0xd8, 0xff, 0xc0, 0x00, 0x0b, 0x08, 0x01, 0x00, 0x01, 0x00, 0x01, 0x11]);
    let chunks = compressed_rope(&malformed, MAX_JPEG_COMPRESSED_BYTES);
    let mut decoder = BoundedStillDecoder::new("image/jpeg", chunks);
    loop {
        let started = std::time::Instant::now();
        let progress = decoder.advance();
        step_ceiling::admit_step(started.elapsed(), format_args!("malformed JPEG worker step exceeded 8 ms in this build profile"));
        match progress {
            BoundedDecodeProgress::Working => {}
            BoundedDecodeProgress::Failed(_) => break,
            BoundedDecodeProgress::Complete(_) => panic!("malformed JPEG decoded"),
        }
    }
}

fn hex_bytes(value: &serde_json::Value) -> Vec<u8> {
    let text = value.as_str().expect("hex text");
    (0..text.len()).step_by(2).map(|at| u8::from_str_radix(&text[at..at + 2], 16).expect("hex byte")).collect()
}

fn photo_fixture(text: &str) -> serde_json::Value {
    serde_json::from_str(text).expect("photo fixture")
}

fn mean_error(image: &ImageRgba8, rgb: &[u8]) -> f64 {
    assert_eq!(image.data.len() / 4 * 3, rgb.len());
    let total: u64 = image.data.chunks_exact(4).zip(rgb.chunks_exact(3)).flat_map(|(ours, theirs)| ours[..3].iter().zip(theirs)).map(|(a, b)| u64::from(a.abs_diff(*b))).sum();
    total as f64 / rgb.len() as f64
}

#[test]
fn exif_written_by_libvips_is_read_back() {
    for case in photo_fixture(include_str!("../🧫️fixtures/📷️photos/🔣️exif.json"))["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let metadata = read_photo_metadata(&hex_bytes(&case["jpeg"]));
        assert_eq!(u64::from(metadata.orientation), case["orientation"].as_u64().unwrap(), "{name}");
        assert_eq!(metadata.make.as_deref(), case["make"].as_str(), "{name}");
        assert_eq!(metadata.model.as_deref(), case["model"].as_str(), "{name}");
        let rational = |value: &serde_json::Value| value.as_array().map(|pair| pair[0].as_f64().unwrap() / pair[1].as_f64().unwrap());
        assert_eq!(metadata.focal_length_mm, rational(&case["focalLength"]), "{name}");
        assert_eq!(metadata.focal_length_35mm, case["focalLength35mm"].as_f64(), "{name}");
        let (width, height) = (case["width"].as_u64().unwrap() as u32, case["height"].as_u64().unwrap() as u32);
        let focal = metadata.focal_length_pixels((width, height), (width, height));
        match case["focalPixels"].as_f64() {
            Some(expected) => assert!((focal.unwrap() - expected).abs() < 1e-6, "{name}: {focal:?} != {expected}"),
            None => assert_eq!(focal, None, "{name}"),
        }
    }
}

#[test]
fn damaged_exif_yields_the_default_without_panicking() {
    let cases = photo_fixture(include_str!("../🧫️fixtures/📷️photos/🔣️exif.json"));
    let bytes = hex_bytes(&cases["cases"][0]["jpeg"]);
    for end in 0..400.min(bytes.len()) {
        let _ = read_photo_metadata(&bytes[..end]);
    }
    for at in 0..300.min(bytes.len()) {
        let mut damaged = bytes.clone();
        damaged[at] ^= 0xFF;
        let _ = read_photo_metadata(&damaged);
    }
    assert_eq!(read_photo_metadata(b"not a photo"), PhotoMetadata::default());
}

#[test]
fn every_orientation_turns_upright_like_libvips() {
    for case in photo_fixture(include_str!("../🧫️fixtures/📷️photos/🔣️orientation.json"))["cases"].as_array().unwrap() {
        let orientation = case["orientation"].as_u64().unwrap() as u8;
        let bytes = hex_bytes(&case["jpeg"]);
        assert_eq!(read_photo_metadata(&bytes).orientation, orientation);
        let upright = apply_orientation(decode_jpeg(&bytes).unwrap(), orientation);
        assert_eq!((u64::from(upright.width), u64::from(upright.height)), (case["upright"]["width"].as_u64().unwrap(), case["upright"]["height"].as_u64().unwrap()), "orientation {orientation}");
        let error = mean_error(&upright, &hex_bytes(&case["upright"]["rgb"]));
        assert!(error < 3.0, "orientation {orientation}: mean error {error}");
    }
}

#[test]
fn area_resize_stays_close_to_libvips_and_fits_the_limits() {
    let fixture = photo_fixture(include_str!("../🧫️fixtures/📷️photos/🔣️downscale.json"));
    let source = decode_png(&hex_bytes(&fixture["png"])).unwrap();
    let (width, height) = (fixture["width"].as_u64().unwrap() as u32, fixture["height"].as_u64().unwrap() as u32);
    assert_eq!(fitted_size(source.width, source.height, width, usize::MAX), (width, height));
    let error = mean_error(&resize_area(&source, width, height), &hex_bytes(&fixture["rgb"]));
    assert!(error < 4.0, "mean error {error}");
    assert_eq!(fitted_size(4032, 3024, 1600, 262_144), (591, 443));
    assert_eq!(fitted_size(640, 480, 1600, 327_680), (640, 480));
    let (bytes, out_width, _) = encode_jpeg_within(source.clone(), 2_000);
    assert!(bytes.len() <= 2_000 && out_width <= source.width);
}

#[test]
fn a_prepared_photo_is_upright_within_the_limits_and_keeps_an_admissible_file_verbatim() {
    let cases = photo_fixture(include_str!("../🧫️fixtures/📷️photos/🔣️exif.json"));
    let by_name = |name: &str| hex_bytes(&cases["cases"].as_array().unwrap().iter().find(|case| case["name"] == name).unwrap()["jpeg"]);
    let turned = prepare_photo(by_name("phone"), "image/jpeg", 1600, 262_144).unwrap();
    assert_eq!((turned.width, turned.height), (48, 64));
    assert_eq!(turned.camera_name.as_deref(), Some("Acme Phone 7"));
    assert!((turned.focal_pixels.unwrap() - 26.0 / 36f64.hypot(24.0) * 80.0).abs() < 1e-6);
    assert_eq!(read_photo_metadata(&turned.bytes).orientation, 1);
    let kept = prepare_photo(by_name("no-exif"), "image/jpeg", 1600, 262_144).unwrap();
    assert_eq!((kept.bytes.clone(), kept.focal_pixels, kept.camera_name.clone()), (by_name("no-exif"), None, None));
    let shrunk = prepare_photo(by_name("sensor-resolution"), "image/jpeg", 32, 262_144).unwrap();
    assert_eq!((shrunk.width, shrunk.height), (32, 24));
    assert!(shrunk.reduced_from.is_some_and(|(width, height)| width > 32 && height > 24));
    assert_eq!((kept.reduced_from, turned.reduced_from), (None, None));
    assert!((shrunk.focal_pixels.unwrap() - 64.0).abs() < 1e-6);
    assert!(prepare_photo(b"nonsense".to_vec(), "image/jpeg", 1600, 262_144).is_err());
}

#[test]
fn photo_format_comes_from_bytes_not_the_browser_mime() {
    let jpeg = photo_fixture(include_str!("../🧫️fixtures/📷️photos/🔣️exif.json"));
    let jpeg = hex_bytes(&jpeg["cases"].as_array().unwrap().iter().find(|case| case["name"] == "no-exif").unwrap()["jpeg"]);
    let png = photo_fixture(include_str!("../🧫️fixtures/📷️photos/🔣️focal-ratio.json"));
    let png = hex_bytes(&png["libvipsPng"]["hex"]);
    for (bytes, expected) in [(jpeg, "image/jpeg"), (png, "image/png")] {
        for declared in ["", "application/octet-stream", "image/jpeg", "image/png"] {
            let photo = prepare_photo(bytes.clone(), declared, 1600, 262_144).unwrap();
            assert_eq!(photo.mime, expected);
            assert_eq!(photo.bytes, bytes);
        }
    }
}

#[test]
fn a_photo_far_above_the_kept_size_is_decoded_reduced_and_keeps_the_focal_length_of_the_stored_raster() {
    let cases = photo_fixture(include_str!("../🧫️fixtures/📷️photos/🔣️exif.json"));
    let phone = hex_bytes(&cases["cases"].as_array().unwrap().iter().find(|case| case["name"] == "phone").unwrap()["jpeg"]);
    assert_eq!(jpeg_size(&phone).unwrap(), (64, 48));
    let reduced = decode_jpeg_covering(&phone, (64, 48), (16, 12)).unwrap();
    assert_eq!((reduced.width, reduced.height), (16, 12));
    let photo = prepare_photo(phone, "image/jpeg", 16, 262_144).unwrap();
    assert_eq!((photo.width, photo.height, photo.reduced_from), (12, 16, Some((48, 64))));
    assert!((photo.focal_pixels.unwrap() - 26.0 / 36f64.hypot(24.0) * 20.0).abs() < 1e-6);
}

#[test]
fn the_bounded_decoder_admits_the_largest_still_the_importers_keep_as_png_and_a_1600_pixel_jpeg() {
    assert_eq!(3_200u64 * 2_400, MAX_STILL_PIXELS);
    let flat = |width: u32, height: u32| ImageRgba8 { width, height, data: vec![96; width as usize * height as usize * 4] };
    for (mime, bytes, width) in [("image/png", encode_png(&flat(3_200, 2_400)).expect("encodes"), 3_200), ("image/jpeg", encode_jpeg(&flat(1_600, 1_200), 65), 1_600)] {
        let mut decoder = BoundedStillDecoder::new(mime, compressed_rope(&bytes, 1_114_112));
        let decoded = loop {
            match decoder.advance() {
                BoundedDecodeProgress::Working => {}
                BoundedDecodeProgress::Complete(image) => break image,
                BoundedDecodeProgress::Failed(error) => panic!("{mime} of {width} pixels: {error:?}"),
            }
        };
        assert_eq!(decoded.width, width);
    }
}

/// 🖼️ A still of noise that stays above the stored-file bound as a PNG is stored as a JPEG within it, at its own size,
/// and reads back in an independent decoder.
#[test]
fn a_png_above_the_stored_bound_is_stored_as_a_jpeg_within_it() {
    let (width, height) = (900u32, 700u32);
    let mut state = 7u32;
    let pixels: Vec<u8> = (0..width * height).flat_map(|_| [(lcg_next(&mut state) * 255.0) as u8, (lcg_next(&mut state) * 255.0) as u8, (lcg_next(&mut state) * 255.0) as u8, 255]).collect();
    let mut source = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut source, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().expect("independent header").write_image_data(&pixels).expect("independent pixels");
    }
    assert!(source.len() > MAX_JPEG_COMPRESSED_BYTES, "noise of {} bytes", source.len());
    let photo = prepare_photo(source, "image/png", 3200, MAX_STILL_PIXELS as usize).expect("large PNG");
    assert_eq!(photo.mime, "image/jpeg");
    assert!(photo.bytes.len() <= MAX_JPEG_COMPRESSED_BYTES, "stored {} bytes", photo.bytes.len());
    let decoded = decode_jpeg(&photo.bytes).expect("stored JPEG");
    assert_eq!((decoded.width, decoded.height), (photo.width, photo.height));
}

/// 📦️ `tiff` as the `APP1` Exif segment of a JPEG and as the `eXIf` chunk of a PNG.
fn exif_containers(tiff: &[u8]) -> [Vec<u8>; 2] {
    let length = u16::try_from(tiff.len() + 8).expect("segment length").to_be_bytes();
    let jpeg = [&[0xFF, 0xD8, 0xFF, 0xE1][..], &length, b"Exif\0\0", tiff, &[0xFF, 0xD9]].concat();
    let size = u32::try_from(tiff.len()).expect("chunk length").to_be_bytes();
    let png = [&b"\x89PNG\r\n\x1a\n"[..], &size, b"eXIf", tiff, &[0; 4], &[0; 4], b"IEND", &[0; 4]].concat();
    [jpeg, png]
}

fn extent(value: &serde_json::Value) -> (u32, u32) {
    (value[0].as_u64().expect("width") as u32, value[1].as_u64().expect("height") as u32)
}

#[test]
fn vendor_exif_blocks_give_the_fixture_focal_ratios() {
    for case in photo_fixture(include_str!("../🧫️fixtures/📷️photos/🔣️focal-ratio.json"))["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let (source, stored) = (extent(&case["source"]), extent(&case["stored"]));
        for photo in exif_containers(&hex_bytes(&case["tiff"])) {
            let metadata = read_photo_metadata(&photo);
            assert_eq!(u64::from(metadata.orientation), case["orientation"].as_u64().unwrap(), "{name}");
            let ratio = metadata.focal_length_pixels(source, stored).map(|pixels| pixels / f64::from(stored.0.max(stored.1)));
            match case["ratio"].as_f64() {
                Some(expected) => assert!((ratio.expect(name) - expected).abs() < 1e-9, "{name}: {ratio:?} != {expected}"),
                None => assert_eq!(ratio, None, "{name}"),
            }
        }
    }
}

#[test]
fn hostile_exif_never_panics() {
    for case in photo_fixture(include_str!("../🧫️fixtures/📷️photos/🔣️focal-ratio.json"))["cases"].as_array().unwrap() {
        for photo in exif_containers(&hex_bytes(&case["tiff"])) {
            for end in 0..photo.len() {
                let _ = read_photo_metadata(&photo[..end]).focal_length_pixels((4032, 3024), (1600, 1200));
            }
            for at in 0..photo.len() {
                for mask in [0x01, 0x80, 0xFF] {
                    let mut damaged = photo.clone();
                    damaged[at] ^= mask;
                    let _ = read_photo_metadata(&damaged).focal_length_pixels((0, 0), (1600, 1200));
                }
            }
        }
    }
}

#[test]
fn a_png_keeps_the_focal_length_its_exif_chunk_states() {
    let fixture = photo_fixture(include_str!("../🧫️fixtures/📷️photos/🔣️focal-ratio.json"));
    let png = &fixture["libvipsPng"];
    let ratio = png["ratio"].as_f64().unwrap();
    let kept = prepare_photo(hex_bytes(&png["hex"]), "image/png", 1600, 262_144).unwrap();
    assert_eq!((kept.width, kept.height), extent(&png["size"]));
    assert!((kept.focal_pixels.unwrap() - ratio * 64.0).abs() < 1e-9);
    let shrunk = prepare_photo(hex_bytes(&png["hex"]), "image/png", 32, 262_144).unwrap();
    assert_eq!((shrunk.width, shrunk.height), (32, 24));
    assert!((shrunk.focal_pixels.unwrap() - ratio * 32.0).abs() < 1e-9);
}

#[test]
fn photos_of_one_camera_share_a_stream_and_other_lenses_get_their_own() {
    for case in photo_fixture(include_str!("../🧫️fixtures/📷️photos/🔣️cameras.json"))["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut streams: Vec<Shot> = Vec::new();
        let taken: Vec<usize> = case["photos"].as_array().unwrap().iter().map(|photo| {
            let shot = Shot { width: photo["width"].as_u64().unwrap() as u32, height: photo["height"].as_u64().unwrap() as u32, focal_pixels: photo["focalPixels"].as_f64() };
            matching_shot(&streams, shot).unwrap_or_else(|| {
                streams.push(shot);
                streams.len() - 1
            })
        }).collect();
        let expected: Vec<usize> = case["streams"].as_array().unwrap().iter().map(|stream| stream.as_u64().unwrap() as usize).collect();
        assert_eq!(taken, expected, "{name}");
    }
}

/// 📏️ A still longer than a JPEG can be is refused instead of failing while it is stored.
#[test]
fn a_still_longer_than_a_jpeg_can_be_is_refused() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📏️still-extents/🔣️.json")).expect("still extents");
    for still in fixture["stills"].as_array().expect("stills") {
        let [width, height] = [&still["width"], &still["height"]].map(|side| side.as_u64().expect("side") as u32);
        let prepared = prepare_photo(encode_png(&ImageRgba8::new(width, height)).expect("encodes"), "image/png", 0, MAX_STILL_PIXELS as usize);
        match still["accepted"].as_bool().expect("verdict") {
            true => assert_eq!(prepared.map(|photo| [photo.width, photo.height]).ok(), Some([width, height]), "{still}"),
            false => assert_eq!(prepared.err(), Some(ImageError::Dimensions), "{still}"),
        }
    }
}

#[test]
fn bilinear_samples_match_the_pixel_blend_at_and_beyond_every_border() {
    for (width, height) in [(1u32, 1u32), (1, 5), (7, 1), (7, 5)] {
        let image = lcg_image(width, height, 9);
        for row in -6..=30 {
            for column in -6..=40 {
                let (x, y) = (column as f32 * 0.25, row as f32 * 0.25);
                let (xf, yf) = (x.clamp(0.0, (width - 1) as f32), y.clamp(0.0, (height - 1) as f32));
                let (x0, y0) = (xf.floor() as u32, yf.floor() as u32);
                let (x1, y1) = ((x0 + 1).min(width - 1), (y0 + 1).min(height - 1));
                let (fx, fy) = (xf - x0 as f32, yf - y0 as f32);
                let top = image.get(x0, y0) * (1.0 - fx) + image.get(x1, y0) * fx;
                let bottom = image.get(x0, y1) * (1.0 - fx) + image.get(x1, y1) * fx;
                assert_eq!(image.sample(x, y), top * (1.0 - fy) + bottom * fy, "{width}×{height} at {x}, {y}");
            }
        }
    }
}
