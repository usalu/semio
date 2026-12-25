//! 🧪️ Every fixture obeys the shared card laws; geometry, sampling and refusals are checked against closed forms.

use super::*;
use laws::{check_case, check_entry, check_refused, svg, BoxServices};

macro_rules! assets {
    ($($name:literal => $mime:literal),+) => {
        fn asset(name: &str) -> CardAsset {
            let (mime, bytes): (&str, &[u8]) = match name {
                $($name => ($mime, include_bytes!(concat!("../🧫️fixtures/", $name))),)+
                _ => panic!("no fixture {name}"),
            };
            CardAsset { mime: mime.into(), bytes: bytes.to_vec() }
        }
    };
}

assets!(
    "alpha.png" => "image/png", "interlaced.png" => "image/png", "palette.png" => "image/png", "deep.png" => "image/png", "gray.png" => "image/png",
    "photo.jpg" => "image/jpeg", "subsampled.jpg" => "image/jpeg", "progressive.jpg" => "image/jpeg", "turned.jpg" => "image/jpeg", "odd.jpg" => "image/jpeg",
    "still.gif" => "image/gif", "animated.gif" => "image/gif", "lossless.webp" => "image/webp", "lossy.webp" => "image/webp"
);

fn turn(size: [f64; 2], content: &str, asset: Option<CardAsset>, fidelity: CardFidelity) -> CardTurn {
    let input = CardInput { size, content: CardContent::parse(content).unwrap(), asset, fidelity };
    run((ENTRY.open)(input), 7, &BoxServices, |_, _| true).unwrap()
}

fn drawn(size: [f64; 2], content: &str, name: &str, fidelity: CardFidelity) -> (CardImage, Vec<CardIssue>) {
    let CardTurn::Ready { drawing, issues } = turn(size, content, Some(asset(name)), fidelity) else { panic!("{name}: not drawn") };
    let CardNode::Group { children, .. } = &drawing.nodes[0] else { panic!("{name}: no clip group") };
    let image = match &children[0] {
        CardNode::Image(image) => image,
        CardNode::Group { children, .. } => match &children[0] {
            CardNode::Image(image) => image,
            _ => panic!("{name}: no image"),
        },
        CardNode::Path(_) => panic!("{name}: no image"),
    };
    (image.clone(), issues)
}

const EXACT: CardFidelity = CardFidelity::Exact { pixels_per_unit: 1.0 };

#[test]
fn images_obey_the_card_laws() {
    check_entry(&ENTRY);
    for (name, content) in CardContent::parse(include_str!("../🧫️fixtures/🔣️cases.json").trim()).unwrap().iter() {
        let CardValue::Text(content) = content else { panic!("{name}") };
        let file = asset(name.split_once(' ').unwrap().0);
        let drawing = check_case(&ENTRY, [160.0, 120.0], content, Some(&file), &BoxServices, 0.0);
        check_case(&ENTRY, [24.0, 18.0], content, Some(&file), &BoxServices, 0.03);
        if let Some(folder) = std::env::var_os("SEMIO_CARD_SVG") {
            std::fs::write(std::path::Path::new(&folder).join(format!("image {name}.svg")), svg(&drawing)).unwrap();
        }
    }
}

#[test]
fn a_reduced_preview_is_written_for_the_oracle() {
    let Some(folder) = std::env::var_os("SEMIO_CARD_SVG") else { return };
    let CardTurn::Ready { drawing, .. } = turn([24.0, 16.0], "{}", Some(asset("photo.jpg")), preview(1.0)) else { panic!("not drawn") };
    std::fs::write(std::path::Path::new(&folder).join("image photo.jpg preview.svg"), svg(&drawing)).unwrap();
}

#[test]
fn fits_place_the_picture_without_resampling() {
    let place = |content: &str| {
        let (image, _) = drawn([160.0, 160.0], content, "alpha.png", EXACT);
        (image.columns, image.rows, image.at, image.size)
    };
    assert_eq!(place("{}"), (64, 48, [0.0, 20.0], [160.0, 120.0]));
    assert_eq!(place("{\"focusY\":1}"), (64, 48, [0.0, 40.0], [160.0, 120.0]));
    assert_eq!(place("{\"fit\":\"stretch\"}"), (64, 48, [0.0, 0.0], [160.0, 160.0]));
    let (columns, rows, at, size) = place("{\"fit\":\"cover\"}");
    assert_eq!((columns, rows), (48, 48));
    assert!((at[0]).abs() < 1e-9 && (size[0] - 160.0).abs() < 1e-9 && (size[1] - 160.0).abs() < 1e-9, "{at:?} {size:?}");
}

#[test]
fn crop_slices_the_visible_pixels() {
    let (whole, _) = drawn([64.0, 48.0], "{}", "alpha.png", EXACT);
    let (part, _) = drawn([48.0, 36.0], "{\"cropLeft\":0.25,\"cropTop\":0.25}", "alpha.png", EXACT);
    assert_eq!((part.columns, part.rows, part.at, part.size), (48, 36, [0.0, 0.0], [48.0, 36.0]));
    for row in 0..36 {
        assert_eq!(part.pixels[row * 48 * 4..][..48 * 4], whole.pixels[((row + 12) * 64 + 16) * 4..][..48 * 4], "row {row}");
    }
    let (flipped, _) = drawn([48.0, 36.0], "{\"cropLeft\":0.25,\"cropTop\":0.25,\"flipHorizontal\":true}", "alpha.png", EXACT);
    assert_eq!(flipped.pixels, part.pixels);
}

#[test]
fn gray_and_opacity_change_only_their_channels() {
    let (color, _) = drawn([64.0, 48.0], "{}", "alpha.png", EXACT);
    let (gray, _) = drawn([64.0, 48.0], "{\"grayscale\":true,\"opacity\":0.5}", "alpha.png", EXACT);
    for (before, after) in color.pixels.chunks(4).zip(gray.pixels.chunks(4)) {
        let luma = (0.2126 * f64::from(before[0]) + 0.7152 * f64::from(before[1]) + 0.0722 * f64::from(before[2])).round() as u8;
        assert_eq!((after[0], after[1], after[2]), (luma, luma, luma));
        assert_eq!(after[3], (f64::from(before[3]) * 0.5).round() as u8);
    }
}

const fn preview(pixels_per_unit: f64) -> CardFidelity {
    CardFidelity::Preview { pixels_per_unit }
}

#[test]
fn previews_average_whole_blocks_down_to_the_screen() {
    let (exact, _) = drawn([16.0, 12.0], "{}", "alpha.png", EXACT);
    let (small, _) = drawn([16.0, 12.0], "{}", "alpha.png", preview(1.0));
    assert_eq!((exact.columns, exact.rows, small.columns, small.rows), (64, 48, 16, 12));
    let block: Vec<usize> = (0..4).flat_map(|row| (0..4).map(move |column| (row * 64 + column) * 4)).collect();
    let alpha: u32 = block.iter().map(|at| u32::from(exact.pixels[at + 3])).sum();
    let red: u32 = block.iter().map(|at| u32::from(exact.pixels[*at]) * u32::from(exact.pixels[at + 3])).sum();
    assert_eq!((u32::from(small.pixels[0]), u32::from(small.pixels[3])), ((red + alpha / 2) / alpha, (alpha + 8) / 16));
}

/// 📏️ The mean absolute color difference between each preview pixel and the exact pixels under it.
fn distance(exact: &CardImage, small: &CardImage) -> f64 {
    let (mut sum, mut count) = (0.0, 0);
    let step = [small.size[0] / f64::from(small.columns), small.size[1] / f64::from(small.rows)];
    for row in 0..small.rows {
        for column in 0..small.columns {
            let from = [small.at[0] + f64::from(column) * step[0], small.at[1] + f64::from(row) * step[1]];
            let span: [std::ops::Range<usize>; 2] = std::array::from_fn(|axis| {
                let (at, size, side) = (exact.at[axis], exact.size[axis], [exact.columns, exact.rows][axis]);
                let index = |edge: f64| (((edge - at) / size * f64::from(side)).round().max(0.0) as usize).min(side as usize);
                index(from[axis])..index(from[axis] + step[axis])
            });
            let under: Vec<usize> = span[1].clone().flat_map(|y| span[0].clone().map(move |x| (y * exact.columns as usize + x) * 4)).collect();
            if under.is_empty() {
                continue;
            }
            for channel in 0..3 {
                let mean = under.iter().map(|at| f64::from(exact.pixels[at + channel])).sum::<f64>() / under.len() as f64;
                sum += (mean - f64::from(small.pixels[((row * small.columns + column) * 4) as usize + channel])).abs();
                count += 1;
            }
        }
    }
    sum / f64::from(count)
}

/// 🧭️ The fixture with its EXIF orientation tag set to `value`.
fn oriented(name: &str, value: u8) -> CardAsset {
    let mut file = asset(name);
    let (at, high) = file
        .bytes
        .windows(4)
        .enumerate()
        .find_map(|(at, tag)| match tag {
            [0x01, 0x12, 0x00, 0x03] => Some((at, 9)),
            [0x12, 0x01, 0x03, 0x00] => Some((at, 8)),
            _ => None,
        })
        .expect("an orientation tag");
    file.bytes[at + high] = value;
    file
}

#[test]
fn reduced_jpeg_previews_stay_in_place_in_every_orientation() {
    for value in 1..=8u8 {
        let size = if value > 4 { [61.0, 93.0] } else { [93.0, 61.0] };
        for (content, scale) in [("{}", 4.0), ("{\"cropLeft\":0.2,\"cropBottom\":0.3,\"flipVertical\":true}", 8.0)] {
            let picture = |fidelity| {
                let CardTurn::Ready { drawing, .. } = turn(size, content, Some(oriented("odd.jpg", value)), fidelity) else { panic!("{value}: not drawn") };
                let CardNode::Group { children, .. } = &drawing.nodes[0] else { panic!("{value}: no clip group") };
                match &children[0] {
                    CardNode::Image(image) => image.clone(),
                    CardNode::Group { children, .. } => match &children[0] {
                        CardNode::Image(image) => image.clone(),
                        _ => panic!("{value}: no image"),
                    },
                    CardNode::Path(_) => panic!("{value}: no image"),
                }
            };
            let (exact, small) = (picture(EXACT), picture(preview(1.0 / scale)));
            assert!(small.columns * 3 < exact.columns, "{value}: {} of {}", small.columns, exact.columns);
            let distance = distance(&exact, &small);
            assert!(distance < 4.0, "orientation {value} {content}: {distance}");
        }
    }
}

#[test]
fn orientation_turns_the_picture_upright() {
    let (image, _) = drawn([64.0, 96.0], "{}", "turned.jpg", EXACT);
    assert_eq!((image.columns, image.rows, image.at, image.size), (64, 96, [0.0, 0.0], [64.0, 96.0]));
}

#[test]
fn low_resolution_warns_below_150_ppi() {
    let codes = |size: [f64; 2], content: &str| drawn(size, content, "photo.jpg", EXACT).1.iter().map(|issue| (issue.code, issue.severity)).collect::<Vec<_>>();
    assert_eq!(codes([96.0, 64.0], "{}"), vec![("image-low-resolution", CardSeverity::Warning)]);
    assert_eq!(codes([46.08, 30.72], "{}"), Vec::new());
    assert_eq!(codes([46.0, 64.0], "{\"fit\":\"stretch\"}"), vec![("image-low-resolution", CardSeverity::Warning)]);
}

#[test]
fn missing_and_broken_files_are_refused() {
    let refused = |content: &str, asset: Option<&CardAsset>| check_refused(&ENTRY, [100.0, 100.0], content, asset, &BoxServices);
    assert_eq!(refused("{}", None), "image-missing");
    let file = |bytes: Vec<u8>| CardAsset { mime: "image/png".into(), bytes };
    assert_eq!(refused("{}", Some(&file(Vec::new()))), "image-unsupported");
    assert_eq!(refused("{}", Some(&file(b"<svg/>".to_vec()))), "image-unsupported");
    for name in ["alpha.png", "photo.jpg", "progressive.jpg", "still.gif"] {
        let whole = asset(name).bytes;
        for length in [8, whole.len() / 2] {
            assert_eq!(refused("{}", Some(&file(whole[..length].to_vec()))), "image-broken", "{name} cut to {length}");
        }
    }
    let mut huge = asset("alpha.png").bytes;
    huge[16..24].copy_from_slice(&[0, 0, 64, 0, 0, 0, 32, 0]);
    assert_eq!(refused("{}", Some(&file(huge))), "image-too-large");
    assert_eq!(refused("{\"cropLeft\":0.5,\"cropRight\":0.5}", Some(&asset("alpha.png"))), "image-crop");
}

#[test]
fn damaged_bytes_never_panic() {
    for name in ["alpha.png", "interlaced.png", "subsampled.jpg", "animated.gif"] {
        let whole = asset(name);
        for at in (0..whole.bytes.len()).step_by(7) {
            let mut damaged = whole.clone();
            damaged.bytes[at] ^= 0xa5;
            let _ = turn([100.0, 100.0], "{}", Some(damaged), EXACT);
        }
    }
}

#[test]
fn small_turns_report_progress_and_a_placeholder() {
    let input = CardInput { size: [96.0, 64.0], content: CardContent::default(), asset: Some(asset("photo.jpg")), fidelity: EXACT };
    let (mut turns, mut last) = (0, 0);
    run((ENTRY.open)(input), 1, &BoxServices, |progress, partial| {
        assert!(progress.done >= last && progress.done <= progress.total);
        assert!(turns == 0 || partial.is_some());
        (turns, last) = (turns + 1, progress.done);
        true
    });
    assert!(turns > 1, "{turns}");
}

#[test]
fn a_decoding_job_reports_the_memory_it_will_hold() {
    let input = CardInput { size: [64.0, 48.0], content: CardContent::default(), asset: Some(asset("alpha.png")), fidelity: EXACT };
    let mut job = (ENTRY.open)(input);
    assert_eq!(job.bytes(), 0);
    assert!(matches!(job.step(CardBudget { units: 1 }, &BoxServices), CardTurn::Pending { .. }));
    assert_eq!(job.bytes(), 2 * 64 * 48 * 4);
}

#[test]
fn a_still_webp_picture_shows_the_pixels_it_was_written_from() {
    let (png, _) = drawn([64.0, 48.0], "{}", "alpha.png", EXACT);
    let (lossless, _) = drawn([64.0, 48.0], "{}", "lossless.webp", EXACT);
    let (lossy, _) = drawn([64.0, 48.0], "{}", "lossy.webp", EXACT);
    assert_eq!((lossless.columns, lossless.rows), (png.columns, png.rows));
    assert!(png.pixels.chunks(4).zip(lossless.pixels.chunks(4)).all(|(left, right)| left == right || left[3] == 0 && right[3] == 0));
    assert_eq!((lossy.columns, lossy.rows), (png.columns, png.rows));
}

#[test]
fn a_picture_names_the_part_of_its_source_it_shows() {
    let (whole, _) = drawn([64.0, 48.0], "{}", "alpha.png", EXACT);
    assert_eq!(whole.window, [0.0, 0.0, 1.0, 1.0]);
    let (part, _) = drawn([48.0, 36.0], "{\"cropLeft\":0.25,\"cropTop\":0.25}", "alpha.png", EXACT);
    assert_eq!(part.window, [0.25, 0.25, 0.75, 0.75]);
    let (covered, _) = drawn([160.0, 160.0], "{\"fit\":\"cover\"}", "alpha.png", EXACT);
    assert_eq!(covered.window, [0.125, 0.0, 0.75, 1.0]);
}
