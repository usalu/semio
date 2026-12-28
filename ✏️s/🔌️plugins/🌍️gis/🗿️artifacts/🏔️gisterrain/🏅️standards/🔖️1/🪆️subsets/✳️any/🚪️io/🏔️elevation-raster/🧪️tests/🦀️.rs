//! 🧪️ The shared elevation raster vectors, written by the Python standard library (`struct`, `zlib`, its own PackBits and LZW
//! writers and projection formulas), and hostile input.

use super::*;

fn options(case: &serde_json::Value) -> ImportOptions<'_> {
    ImportOptions {
        name: case["file"].as_str().unwrap(),
        system: SystemChoice::parse(case["system"].as_str().unwrap_or("auto"), case["zone"].as_u64().unwrap_or(32) as u32).unwrap(),
        lowest: case["lowest"].as_f64().unwrap_or(0.0),
        highest: case["highest"].as_f64().unwrap_or(1000.0),
    }
}

fn kind(notice: &Notice) -> &'static str {
    match notice {
        Notice::Reprojected { .. } => "reprojected",
        Notice::PlacedAtZero => "placed-at-zero",
        Notice::HeightRange { .. } => "height-range",
        _ => "other",
    }
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️.json")).unwrap()
}

#[test]
fn every_format_matches_the_independent_vectors() {
    for case in fixture()["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let (source, notices) = import(case["payload"].as_str().unwrap(), options(case), &GisTerrainSnapshot::default()).unwrap_or_else(|error| panic!("{name}: {error:?}"));
        let expected: Vec<Vec<i32>> = serde_json::from_value(case["rowsMillimetres"].clone()).unwrap();
        let tolerance = case["toleranceMillimetres"].as_i64().unwrap();
        assert_eq!(source.rows_millimetres.len(), expected.len(), "{name}");
        for (row, (actual, expected)) in source.rows_millimetres.iter().zip(&expected).enumerate() {
            assert_eq!(actual.len(), expected.len(), "{name}");
            for (column, (&actual, &expected)) in actual.iter().zip(expected).enumerate() {
                assert!((i64::from(actual) - i64::from(expected)).abs() <= tolerance, "{name} [{column},{row}]: {actual} != {expected}");
            }
        }
        if let Ok(bounds) = serde_json::from_value::<[f64; 4]>(case["bounds"].clone()) {
            assert!(source.bounds.iter().zip(bounds).all(|(actual, expected)| (actual - expected).abs() < 1e-7), "{name}: {:?} != {bounds:?}", source.bounds);
        }
        assert_eq!(source.missing_samples.as_deref(), case["missingSamples"].as_str(), "{name}");
        assert_eq!(notices.iter().map(kind).collect::<Vec<_>>(), serde_json::from_value::<Vec<String>>(case["notices"].clone()).unwrap(), "{name}");
    }
}

#[test]
fn refusals_name_their_reason() {
    for case in fixture()["refused"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut case = case.clone();
        case["system"] = "auto".into();
        let result = import(case["payload"].as_str().unwrap(), options(&case), &GisTerrainSnapshot::default());
        match case["error"].as_str() {
            Some(expected) => assert_eq!(result.map(|_| ()).map_err(|error| format!("{error:?}")), Err(format!("Grid({expected})")), "{name}"),
            None => assert!(result.is_err(), "{name}"),
        }
    }
}

#[test]
fn truncated_and_damaged_files_are_refused_without_a_panic() {
    for case in fixture()["cases"].as_array().unwrap() {
        let payload = case["payload"].as_str().unwrap();
        let binary = payload.starts_with("data:");
        let bytes = if binary {
            let data = Payload::of(payload).unwrap();
            let mut bytes = vec![0; data.len()];
            data.exact(0, &mut bytes).unwrap();
            bytes
        } else {
            payload.as_bytes().to_vec()
        };
        let stride = (bytes.len() / 97).max(1);
        let options = options(case);
        for length in (0..bytes.len()).step_by(stride) {
            let cut = if binary { format!("data:x;base64,{}", encode(&bytes[..length])) } else { String::from_utf8_lossy(&bytes[..length]).into_owned() };
            let result = import(&cut, options, &GisTerrainSnapshot::default());
            if binary && options.name.ends_with(".tif") && length < bytes.len() * 3 / 4 {
                assert!(result.is_err(), "{} cut at {length}", case["name"]);
            }
        }
        for at in (0..bytes.len()).step_by(stride) {
            let mut damaged = bytes.clone();
            damaged[at] ^= 0xa5;
            let damaged = if binary { format!("data:x;base64,{}", encode(&damaged)) } else { String::from_utf8_lossy(&damaged).into_owned() };
            let _ = import(&damaged, options, &GisTerrainSnapshot::default());
        }
    }
}

fn encode(bytes: &[u8]) -> String {
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let bits = chunk.iter().enumerate().fold(0_u32, |bits, (index, &byte)| bits | u32::from(byte) << (16 - 8 * index));
        for index in 0..4 {
            out.push(if index <= chunk.len() { char::from(alphabet[(bits >> (18 - 6 * index)) as usize & 63]) } else { '=' });
        }
    }
    out
}

#[test]
fn an_srtm_tile_is_placed_by_its_name_and_keeps_its_voids() {
    let side = 1201;
    let mut bytes = Vec::with_capacity(side * side * 2);
    for row in 0..side {
        for column in 0..side {
            let metres = if row < 40 && column < 40 { i16::MIN } else { (column / 100) as i16 + 10 * ((side - 1 - row) / 100) as i16 };
            bytes.extend_from_slice(&metres.to_be_bytes());
        }
    }
    let payload = format!("data:x;base64,{}", encode(&bytes));
    let (source, _) = import(&payload, ImportOptions { name: "s46W007.SRTMGL3.hgt", ..Default::default() }, &GisTerrainSnapshot::default()).unwrap();
    assert_eq!(source.bounds, [-7.0, -46.0, -6.0, -45.0]);
    assert_eq!(source.dimensions(), Some((129, 129)));
    assert_eq!(source.rows_millimetres[0][0], 0);
    assert_eq!(source.rows_millimetres[0][128], 12_000);
    assert_eq!(source.rows_millimetres[128][128], 132_000);
    assert!(source.missing_samples.is_some());
}
