//! 🧪️ Laws of the codec over the shared fixtures; the expected projections come from an independent Python writer and the
//! `imageio-*` documents from Apple ImageIO.

use crate::*;

#[path = "section-divider-law.rs"]
mod section_divider_law;

#[path = "cmyk-layer-law.rs"]
mod cmyk_layer_law;

macro_rules! fixture {
    ($name:literal) => {
        include_bytes!(concat!("🧫️fixtures/", $name))
    };
}

const WRITTEN: [(&str, &[u8], &str); 9] = [
    ("rgb8-raw-layers", fixture!("rgb8-raw-layers.psd"), include_str!("🧫️fixtures/rgb8-raw-layers.json")),
    ("rgb8-rle-groups", fixture!("rgb8-rle-groups.psd"), include_str!("🧫️fixtures/rgb8-rle-groups.json")),
    ("rgb16-zip-prediction", fixture!("rgb16-zip-prediction.psd"), include_str!("🧫️fixtures/rgb16-zip-prediction.json")),
    ("gray8-zip", fixture!("gray8-zip.psd"), include_str!("🧫️fixtures/gray8-zip.json")),
    ("cmyk8-rle", fixture!("cmyk8-rle.psd"), include_str!("🧫️fixtures/cmyk8-rle.json")),
    ("indexed8-transparent", fixture!("indexed8-transparent.psd"), include_str!("🧫️fixtures/indexed8-transparent.json")),
    ("psb-rgb8-rle", fixture!("psb-rgb8-rle.psb"), include_str!("🧫️fixtures/psb-rgb8-rle.json")),
    ("psb-rgb16-zip", fixture!("psb-rgb16-zip.psb"), include_str!("🧫️fixtures/psb-rgb16-zip.json")),
    ("psb-rgb16-zip-composite", fixture!("psb-rgb16-zip-composite.psb"), include_str!("🧫️fixtures/psb-rgb16-zip-composite.json")),
];

fn read(bytes: &[u8]) -> Result<(PsdDocument, Vec<PsdNotice>), PsdError> {
    decode_psd(bytes, PsdLimits::default(), &mut |_| true)
}

fn text(value: &str) -> String {
    let mut out = String::from("\"");
    for character in value.chars() {
        match character {
            '"' | '\\' => out.extend(['\\', character]),
            character if (character as u32) < 32 => out.push_str(&format!("\\u{:04x}", character as u32)),
            character => out.push(character),
        }
    }
    out + "\""
}

fn list(items: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", items.into_iter().collect::<Vec<_>>().join(","))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn keys(blocks: &[PsdBlock]) -> String {
    list(blocks.iter().map(|block| text(&String::from_utf8_lossy(&block.key))))
}

fn layer_json(layer: &PsdLayer) -> String {
    let rect = |rect: PsdRect| format!("[{},{},{},{}]", rect.top, rect.left, rect.bottom, rect.right);
    let mask = layer.mask.as_ref().map_or("null".into(), |mask| format!("{{\"rect\":{},\"default\":{},\"disabled\":{}}}", rect(mask.rect), mask.default_color, mask.disabled()));
    let planes = list(layer.planes.iter().map(|plane| format!("{{\"id\":{},\"data\":\"{}\"}}", plane.id, hex(&plane.data))));
    let children = layer.group.as_ref().map_or("null".into(), |group| list(group.children.iter().map(layer_json)));
    format!(
        "{{\"name\":{},\"rect\":{},\"blend\":\"{}\",\"opacity\":{},\"visible\":{},\"clipping\":{},\"mask\":{mask},\"blocks\":{},\"planes\":{planes},\"children\":{children}}}",
        text(&layer.name), rect(layer.rect), layer.blend.name(), layer.opacity, layer.visible(), layer.clipping, keys(&layer.blocks)
    )
}

fn document_json(document: &PsdDocument, notices: &[PsdNotice]) -> String {
    format!(
        "{{\"version\":\"{}\",\"width\":{},\"height\":{},\"depth\":{},\"colorMode\":\"{}\",\"sourceColorMode\":\"{}\",\"mergedAlpha\":{},\"notices\":{},\"resources\":{},\"blocks\":{},\"layers\":{},\"composite\":{}}}",
        if document.version == PsdVersion::Psb { "psb" } else { "psd" },
        document.width,
        document.height,
        document.depth,
        document.color_mode.name(),
        document.source_color_mode.name(),
        document.merged_alpha,
        list(notices.iter().map(|notice| text(notice.code))),
        list(document.resources.iter().map(|resource| resource.id.to_string())),
        keys(&document.blocks),
        list(document.layers.iter().map(layer_json)),
        list(document.composite.iter().map(|plane| format!("\"{}\"", hex(plane)))),
    )
}

#[test]
fn every_fixture_reads_as_its_independent_projection() {
    for (name, bytes, expected) in WRITTEN {
        let (document, notices) = read(bytes).unwrap_or_else(|error| panic!("{name}: {error:?}"));
        assert_eq!(document_json(&document, &notices), expected, "{name}");
    }
}

#[test]
fn smallest_steps_give_the_same_document() {
    for (name, bytes, _) in WRITTEN {
        let mut decoder = PsdDecoder::new(bytes, PsdLimits::default()).unwrap();
        let mut last = 0;
        let mut turns = 0;
        loop {
            let progress = decoder.step(1).unwrap();
            assert!(progress.completed >= last && progress.completed <= progress.total, "{name}");
            last = progress.completed;
            turns += 1;
            assert!(turns < 100_000, "{name}");
            if progress.done {
                break;
            }
        }
        assert!(turns > 1, "{name}");
        assert_eq!(decoder.finish().unwrap(), read(bytes).unwrap(), "{name}");
    }
}

#[test]
fn every_compression_round_trips_without_loss() {
    for (name, bytes, _) in WRITTEN {
        let (mut document, _) = read(bytes).unwrap();
        document.source_color_mode = document.color_mode;
        document.color_mode_data.clear();
        for method in PsdCompression::ALL {
            let written = encode_psd(&document, PsdEncodeOptions { layers: method, composite: method }, &mut |_| true).unwrap();
            assert_eq!(read(&written).unwrap().0, document, "{name} {method:?}");
        }
    }
}

#[test]
fn long_runs_and_noise_survive_packbits() {
    let noise: Vec<u8> = (0..1000_u32).map(|index| (index.wrapping_mul(2_654_435_761) >> 24) as u8).collect();
    for row in [vec![7_u8; 1000], noise, (0..1000).map(|index| (index / 3 % 2) as u8).collect()] {
        let plane = PsdPlane { id: 0, data: row.clone() };
        let document = PsdDocument { width: 1000, height: 1, depth: 8, color_mode: PsdColorMode::Grayscale, source_color_mode: PsdColorMode::Grayscale, layers: vec![PsdLayer { name: "row".into(), rect: PsdRect { top: 0, left: 0, bottom: 1, right: 1000 }, planes: vec![plane], ..PsdLayer::default() }], composite: vec![row], ..PsdDocument::default() };
        let written = encode_psd(&document, PsdEncodeOptions::default(), &mut |_| true).unwrap();
        assert_eq!(read(&written).unwrap().0, document);
    }
}

#[test]
fn documents_written_by_imageio_are_read() {
    let eight = |x: usize, y: usize, k: usize| ((x * 40 + y * 7 + k * 60) % 256) as u8;
    let (document, _) = read(fixture!("imageio-rgb8.psd")).unwrap();
    assert_eq!((document.width, document.height, document.depth), (5, 3, 8));
    for (k, plane) in document.composite.iter().take(3).enumerate() {
        assert_eq!(*plane, (0..15).map(|at| eight(at % 5, at / 5, k)).collect::<Vec<_>>());
    }
    let (document, _) = read(fixture!("imageio-rgb16.psd")).unwrap();
    assert_eq!(document.depth, 16);
    for (k, plane) in document.composite.iter().take(3).enumerate() {
        for (at, pair) in plane.chunks_exact(2).enumerate() {
            let expected = ((at % 5 * 9000 + at / 5 * 700 + k * 13001) % 65536) as i64;
            assert!((i64::from(u16::from_be_bytes([pair[0], pair[1]])) - expected).abs() <= 2, "{at} {k}");
        }
    }
    let damaged = fixture!("imageio-rgba8.psd");
    assert_eq!(read(damaged).unwrap_err(), PsdError::Malformed("a PackBits row"));
    let (document, _) = decode_psd(damaged, PsdLimits { composite_only: true, ..PsdLimits::default() }, &mut |_| true).unwrap();
    assert!(document.layers.is_empty());
    assert_eq!(document.composite.len(), 4);
    assert_eq!(document.composite[3], (0..15).map(|at| if at % 5 < 3 { 255 } else { 100 }).collect::<Vec<u8>>());
}

#[test]
fn layers_and_masks_become_eight_bit_pixels() {
    let (document, _) = read(fixture!("rgb16-zip-prediction.psd")).unwrap();
    let pixels = document.layer_rgba8(&document.layers[0]);
    assert_eq!(pixels.len(), 6 * 4 * 4);
    let plane = document.layers[0].plane(0).unwrap();
    assert_eq!(pixels[4], ((u32::from(u16::from_be_bytes([plane[2], plane[3]])) * 255 + 32_767) / 65_535) as u8);
    let (document, _) = read(fixture!("gray8-zip.psd")).unwrap();
    let grey = document.layer_rgba8(&document.layers[0]);
    assert!(grey.chunks_exact(4).all(|pixel| pixel[0] == pixel[1] && pixel[1] == pixel[2]));
    assert_eq!(document.composite_rgba8().len(), 6 * 4 * 4);
    let (document, _) = read(fixture!("rgb8-raw-layers.psd")).unwrap();
    let layer = &document.layers[2];
    let bounds = PsdRect { top: 0, left: 1, bottom: 2, right: 5 };
    let coverage = document.mask_coverage8(layer, bounds).unwrap();
    let plane = layer.plane(-2).unwrap();
    assert_eq!(coverage, vec![255, plane[0], plane[1], 255, 255, plane[2], plane[3], 255]);
    assert_eq!(PsdBlend::from_name("colorDodge"), Some(PsdBlend::ColorDodge));
}

#[test]
fn guides_round_trip() {
    let guides = [PsdGuide { horizontal: true, position: 12.5 }, PsdGuide { horizontal: false, position: -3.0 }];
    let document = PsdDocument { resources: vec![PsdGuide::resource(&guides)], ..PsdDocument::default() };
    assert_eq!(document.guides(), guides);
}

#[test]
fn refusals_are_typed_and_bilingual() {
    assert_eq!(read(fixture!("lab8-refused.psd")).unwrap_err(), PsdError::UnsupportedColorMode(9));
    assert_eq!(read(b"GIF89a").unwrap_err(), PsdError::NotPsd);
    let mut bytes = fixture!("rgb8-raw-layers.psd").to_vec();
    bytes[5] = 3;
    assert_eq!(read(&bytes).unwrap_err(), PsdError::UnsupportedVersion(3));
    let mut bytes = fixture!("rgb8-raw-layers.psd").to_vec();
    bytes[23] = 32;
    assert_eq!(read(&bytes).unwrap_err(), PsdError::UnsupportedDepth(32));
    let mut bytes = fixture!("psb-rgb8-rle.psb").to_vec();
    bytes[14..18].copy_from_slice(&300_000_u32.to_be_bytes());
    assert!(matches!(read(&bytes), Err(PsdError::Limit { .. })));
    let limits = PsdLimits { maximum_decoded_bytes: 16, ..PsdLimits::default() };
    assert!(matches!(PsdDecoder::new(fixture!("rgb8-raw-layers.psd"), limits), Err(PsdError::Limit { what: "decoded bytes", .. })));
    for error in [PsdError::NotPsd, PsdError::Cancelled, PsdError::Truncated("x"), PsdError::UnsupportedColorMode(9)] {
        assert_ne!(error.message(PsdLanguage::En), error.message(PsdLanguage::De));
    }
    assert!(PSD_NOTICES.iter().all(|(_, en, de)| !en.is_empty() && !de.is_empty() && en != de));
}

#[test]
fn every_truncation_is_refused_and_no_damage_panics() {
    for (name, bytes, _) in WRITTEN {
        for length in 0..bytes.len() {
            assert!(read(&bytes[..length]).is_err(), "{name} cut at {length}");
        }
        for at in 0..bytes.len() {
            for flip in [0x01, 0x80, 0xff] {
                let mut damaged = bytes.to_vec();
                damaged[at] ^= flip;
                let _ = read(&damaged).map(|(document, _)| {
                    for layer in &document.layers {
                        let _ = PsdEffects::read(layer, 120.0);
                        let _ = PsdAdjustment::read(layer);
                    }
                    let _ = encode_psd(&document, PsdEncodeOptions::default(), &mut |_| true);
                });
            }
        }
    }
}

#[test]
fn reading_and_writing_cancel() {
    let bytes = fixture!("rgb8-rle-groups.psd");
    assert_eq!(decode_psd(bytes, PsdLimits::default(), &mut |_| false).unwrap_err(), PsdError::Cancelled);
    let mut decoder = PsdDecoder::new(bytes, PsdLimits::default()).unwrap();
    decoder.step(1).unwrap();
    decoder.cancel();
    assert_eq!(decoder.step(1).unwrap_err(), PsdError::Cancelled);
    let (document, _) = read(bytes).unwrap();
    for method in PsdCompression::ALL {
        let options = PsdEncodeOptions { layers: method, composite: method };
        assert_eq!(encode_psd(&document, options, &mut |_| false).unwrap_err(), PsdError::Cancelled, "{method:?}");
    }
}

#[test]
fn effects_and_adjustments_round_trip() {
    let effects = PsdEffects {
        drop_shadow: Some(PsdShadow { color: [1, 2, 3], opacity: 0.5, angle: 120.0, distance: 5.0, blur: 8.0 }),
        inner_shadow: Some(PsdShadow { color: [4, 5, 6], opacity: 1.0, angle: -45.0, distance: 2.0, blur: 0.0 }),
        outer_glow: Some(PsdGlow { color: [255, 255, 190], opacity: 0.75, size: 12.0 }),
        inner_glow: Some(PsdGlow { color: [9, 8, 7], opacity: 0.25, size: 3.0 }),
        color_overlay: Some([255, 0, 0, 255]),
        gradient: Some(PsdGradient { from: [0, 0, 0, 255], to: [255, 255, 255, 0], angle: 90.0 }),
        stroke: Some(PsdStroke { color: [10, 20, 30], opacity: 1.0, size: 3.0, position: PsdStrokePosition::Inside }),
        ignored: Vec::new(),
    };
    let layer = PsdLayer { blocks: vec![effects.block()], ..PsdLayer::default() };
    assert_eq!(PsdEffects::read(&layer, 0.0).unwrap(), Some(effects));
    let levels = PsdLevels { input_black: 10, input_white: 240, output_black: 5, output_white: 250, gamma: 180 };
    for adjustment in [
        PsdAdjustment::Threshold { level: 99 },
        PsdAdjustment::Posterize { levels: 5 },
        PsdAdjustment::Levels([levels, PsdLevels::IDENTITY, levels, PsdLevels::IDENTITY]),
        PsdAdjustment::ColorBalance { shadows: [-10, 0, 10], midtones: [1, 2, 3], highlights: [100, -100, 0], preserve_luminosity: true },
        PsdAdjustment::HueSaturation { colorize: false, hue: -30, saturation: 40, lightness: -5 },
        PsdAdjustment::Exposure { exposure: 1.5, offset: -0.25, gamma: 2.0 },
        PsdAdjustment::BrightnessContrast { brightness: -50, contrast: 25 },
    ] {
        let layer = PsdLayer { blocks: vec![adjustment.block()], ..PsdLayer::default() };
        assert_eq!(PsdAdjustment::read(&layer), Some(adjustment));
    }
}

#[test]
fn prediction_resumes_at_adversarial_byte_boundaries() {
    let mut invalid=vec![1,2,3];
    let (mut cursor,mut carry)=(0,0);
    assert_eq!(crate::compression::unpredict_chunk(&mut invalid,3,2,&mut cursor,&mut carry,3),0);
    assert_eq!((invalid,cursor,carry),(vec![1,2,3],0,0));
    for line in include_str!("🧫️fixtures/prediction-rows.txt").lines() {
        let fields:Vec<_>=line.split("|").collect();
        let sample:usize=fields[0].parse().unwrap();
        let row:usize=fields[1].parse().unwrap();
        let decode=|hex:&str|hex.as_bytes().chunks_exact(2).map(|pair|u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect::<Vec<_>>();
        let original=decode(fields[2]);
        let expected=decode(fields[3]);
        let varied:Vec<usize>=fields[4].split(",").map(|value|value.parse().unwrap()).collect();
        for budgets in [vec![1],varied] {
            let mut actual=original.clone();
            let mut cursor=0;
            let mut carry=0;
            assert_eq!(crate::compression::unpredict_chunk(&mut actual,row,sample,&mut cursor,&mut carry,0),0);
            assert_eq!(actual,original);
            for budget in budgets.iter().copied().cycle() {
                let before=cursor;
                let work=crate::compression::unpredict_chunk(&mut actual,row,sample,&mut cursor,&mut carry,budget);
                assert_eq!(work,budget.min(actual.len()-before));
                assert_eq!(cursor,before+work);
                let mut partial=original.clone();
                for at in 0..cursor {
                    let position=at%row;
                    if sample==1 { partial[at]=expected[at]; }
                    else if position>=2 { let corrected=if position%2==0 {at+1} else {at-1}; partial[corrected]=expected[corrected]; }
                }
                assert_eq!(actual,partial,"sample={sample} cursor={cursor}");
                if cursor==actual.len() { break; }
            }
            assert_eq!(actual,expected);
            assert_eq!(crate::compression::unpredict_chunk(&mut actual,row,sample,&mut cursor,&mut carry,1),0);
        }
    }
}

#[test]
fn composite_split_resumes_across_plane_boundaries() {
    for line in include_str!("🧫️fixtures/composite-split.txt").lines() {
        let fields:Vec<_>=line.split("|").collect();
        let plane_size:usize=fields[0].parse().unwrap();
        let decode=|hex:&str|hex.as_bytes().chunks_exact(2).map(|pair|u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect::<Vec<_>>();
        let source=decode(fields[1]);
        let expected:Vec<Vec<u8>>=fields[2].split(",").map(decode).collect();
        let varied:Vec<usize>=fields[3].split(",").map(|value|value.parse().unwrap()).collect();
        for budgets in [vec![1],varied] {
            let mut cursor=0;
            let mut partial=Vec::new();
            let mut planes=Vec::new();
            assert_eq!(crate::decode::split_composite_chunk(&source,plane_size,&mut planes,&mut partial,&mut cursor,0).unwrap(),0);
            for budget in budgets.iter().copied().cycle() {
                let before=cursor;
                let copied=crate::decode::split_composite_chunk(&source,plane_size,&mut planes,&mut partial,&mut cursor,budget).unwrap();
                assert_eq!(copied,budget.min(source.len()-before));
                assert_eq!(cursor,before+copied);
                assert_eq!(planes,expected[..cursor/plane_size]);
                assert_eq!(partial,source[cursor/plane_size*plane_size..cursor]);
                if cursor==source.len() { break; }
            }
            assert_eq!(planes,expected);
            assert!(partial.is_empty());
        }
        let mut partial=Vec::new();
        let mut planes=Vec::new();
        let mut cursor=0;
        assert!(crate::decode::split_composite_chunk(&source,plane_size+1,&mut planes,&mut partial,&mut cursor,1).is_err());
        assert!(planes.is_empty() && partial.is_empty() && cursor==0);
    }
}

#[test]
fn packbits_resumes_with_bounded_work() {
    use crate::compression::{unpack_bits_chunk, PackBitsCursor};
    for line in include_str!("🧫️fixtures/packbits-chunks.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let hex = |s: &str| (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i+2],16).unwrap()).collect::<Vec<_>>();
        let packed=hex(fields[0]);
        let expected=hex(fields[1]);
        let budgets:Vec<usize>=fields[2].split(',').map(|s|s.parse().unwrap()).collect();
        let mut cursor=PackBitsCursor::default();
        let mut out=Vec::new();
        assert_eq!(unpack_bits_chunk(&packed,expected.len(),&mut out,&mut cursor,0).unwrap(),(0,false));
        let mut turn=0;
        loop {
            let budget=budgets[turn%budgets.len()];
            let (work,done)=unpack_bits_chunk(&packed,expected.len(),&mut out,&mut cursor,budget).unwrap();
            assert!(work>0 && work<=budget);
            assert!(expected.starts_with(&out));
            turn+=1;
            assert!(turn<packed.len()+expected.len()+1);
            if done {break;}
        }
        assert_eq!(out,expected);
    }
    let mut prefix=vec![42,43];
    let mut cursor=PackBitsCursor::at_output(prefix.len());
    assert_eq!(unpack_bits_chunk(&[0,9],1,&mut prefix,&mut cursor,2).unwrap(),(2,true));
    assert_eq!(prefix,[42,43,9]);
    for packed in [&[2,1,2][..], &[255][..], &[1,1,2][..], &[128][..]] {
        let mut cursor=PackBitsCursor::default();
        let mut out=Vec::new();
        let expected=if packed.len()==3 && packed[0]==1 {1} else {3};
        assert!(unpack_bits_chunk(packed,expected,&mut out,&mut cursor,10).is_err());
    }
}
