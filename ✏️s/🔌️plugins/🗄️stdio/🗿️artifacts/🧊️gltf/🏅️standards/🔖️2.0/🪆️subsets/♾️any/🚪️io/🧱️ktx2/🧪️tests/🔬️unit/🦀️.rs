//! 🧪️ Every level of the fixtures decodes to the pixels of the basis transcoder of three.js, Zstandard streams of libzstd
//! decompress to their source, and damaged input is refused without a panic.

use super::*;

const ENCODED: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(text: &str) -> Vec<u8> {
    let (mut held, mut bits, mut out) = (0u32, 0, Vec::new());
    for letter in text.bytes().filter(|letter| *letter != b'=') {
        held = (held << 6) | ENCODED.bytes().position(|own| own == letter).expect("base64") as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((held >> bits) as u8);
        }
    }
    out
}

fn fnv(bytes: &[u8]) -> String {
    format!("{:016x}", bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x100_0000_01b3)))
}

fn fixture(text: &str, list: &str) -> Vec<serde_json::Value> {
    serde_json::from_str::<serde_json::Value>(text).expect("fixture")[list].as_array().expect("list").clone()
}

fn textures() -> Vec<(String, Vec<u8>, Vec<serde_json::Value>)> {
    fixture(include_str!("../🧫️fixtures/ktx2.json"), "textures").into_iter().map(|entry| (entry["name"].as_str().expect("name").to_string(), base64(entry["ktx2"].as_str().expect("ktx2")), entry["levels"].as_array().expect("levels").clone())).collect()
}

#[test]
fn every_level_matches_the_reference_transcoder() {
    for (name, bytes, levels) in textures() {
        assert_eq!(info(&bytes).expect(&name).levels as usize, levels.len(), "{name}");
        for (level, expected) in levels.iter().enumerate() {
            let image = decode_level(&bytes, level as u32, 1 << 22).unwrap_or_else(|refusal| panic!("{name} level {level}: {refusal}"));
            assert_eq!((u64::from(image.width), u64::from(image.height)), (expected["width"].as_u64().unwrap(), expected["height"].as_u64().unwrap()), "{name} level {level}");
            if let Some(rgba) = expected["rgba"].as_str() {
                assert_eq!(image.pixels, base64(rgba), "{name} level {level}");
            }
            assert_eq!(fnv(&image.pixels), expected["fnv"].as_str().unwrap(), "{name} level {level}");
        }
    }
}

#[test]
fn zstandard_streams_of_libzstd_decompress() {
    for entry in fixture(include_str!("../🧫️fixtures/zstd.json"), "streams") {
        let name = entry["name"].as_str().expect("name");
        let compressed = base64(entry["compressed"].as_str().expect("compressed"));
        let length = entry["length"].as_u64().expect("length") as usize;
        let plain = zstd::decompress(&compressed, length).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(fnv(&plain), entry["fnv"].as_str().unwrap(), "{name}");
        assert!(length == 0 || zstd::decompress(&compressed, length - 1).is_err(), "{name} longer than expected");
        assert!(zstd::decompress(&compressed, length + 1).is_err(), "{name} shorter than expected");
    }
}

#[test]
fn levels_are_chosen_by_their_longest_side() {
    let (_, bytes, _) = textures().into_iter().find(|(name, ..)| name == "etc1s-tiles").expect("tiles");
    let info = info(&bytes).expect("info");
    assert_eq!([info.level_within(4096), info.level_within(256), info.level_within(100), info.level_within(0)], [0, 0, 2, 8]);
    assert_eq!(decode_level(&bytes, 0, 16), Err(Ktx2Refusal::TooLarge));
}

#[test]
fn what_is_not_read_is_named() {
    assert_eq!(info(b"\x89PNG\r\n\x1a\n"), Err(Ktx2Refusal::NotKtx2));
    let (_, mut bytes, _) = textures().remove(0);
    bytes[32] = 6;
    assert!(matches!(info(&bytes), Err(Ktx2Refusal::Unsupported(_))));
}

#[test]
fn damaged_files_are_refused_without_panicking() {
    for (_, bytes, _) in textures() {
        for length in (0..bytes.len()).step_by(7) {
            let _ = decode_level(&bytes[..length], 0, 1 << 22);
        }
        let mut seed = 1u32;
        for _ in 0..600 {
            let mut damaged = bytes.clone();
            for _ in 0..3 {
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
                let at = (seed >> 8) as usize % damaged.len();
                damaged[at] ^= (seed >> 3) as u8;
            }
            let _ = decode_level(&damaged, 0, 1 << 22);
        }
    }
    for entry in fixture(include_str!("../🧫️fixtures/zstd.json"), "streams") {
        let compressed = base64(entry["compressed"].as_str().expect("compressed"));
        let length = entry["length"].as_u64().expect("length") as usize;
        for at in (0..compressed.len()).step_by(compressed.len() / 200 + 1) {
            let mut damaged = compressed.clone();
            damaged[at] ^= 0x5a;
            let _ = zstd::decompress(&damaged, length);
            let _ = zstd::decompress(&compressed[..at], length);
        }
    }
}
