//! 🔬️ The decoder against `draco.json`: streams of the draco3d encoder with the values of the draco3d decoder, and hostile
//! variants of every stream.

use super::*;
use serde_json::Value;
use std::path::PathBuf;

fn base64(text: &str) -> Vec<u8> {
    let (mut out, mut buffer, mut bits) = (Vec::new(), 0u32, 0u32);
    for byte in text.bytes().filter(|byte| *byte != b'=') {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            _ => 63,
        };
        buffer = (buffer << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
        }
    }
    out
}

fn fixture(name: &str, member: &str) -> Vec<Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../🧪️tests/🧫️fixtures").join(name);
    let fixture: Value = serde_json::from_slice(&std::fs::read(&path).expect("fixture")).expect("json");
    fixture[member].as_array().expect(member).clone()
}

fn cases() -> Vec<Value> {
    fixture("draco.json", "cases")
}

fn fnv(bytes: &[u8]) -> String {
    format!("{:016x}", bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x100_0000_01b3)))
}

fn number(value: &Value) -> usize {
    value.as_u64().expect("number") as usize
}

fn matches(expected: &Value, actual: &[u8]) -> bool {
    match expected["base64"].as_str() {
        Some(text) => base64(text) == actual,
        None => expected["fnv1a"].as_str() == Some(fnv(actual).as_str()),
    }
}

fn wanted(case: &Value) -> Vec<(String, u32)> {
    case["attributes"].as_array().expect("attributes").iter().map(|attribute| (attribute["semantic"].as_str().expect("semantic").to_string(), number(&attribute["id"]) as u32)).collect()
}

const LIMITS: DracoLimits = DracoLimits { triangles: 1 << 20, points: 1 << 20, bytes: 1 << 28 };

#[test]
fn decoding_matches_the_reference_decoder() {
    for case in cases() {
        let name = case["name"].as_str().expect("name");
        let bytes = base64(case["draco"].as_str().expect("draco"));
        let mesh = decode(&bytes, &wanted(&case), &LIMITS).unwrap_or_else(|refusal| panic!("{name}: {refusal}"));
        assert_eq!((mesh.indices.len(), mesh.points), (number(&case["triangles"]) * 3, number(&case["points"])), "{name}");
        assert!(matches(&case["indices"], &mesh.indices.iter().flat_map(|index| index.to_le_bytes()).collect::<Vec<_>>()), "{name}: indices");
        for (attribute, expected) in mesh.attributes.iter().zip(case["attributes"].as_array().expect("attributes")) {
            let component = match number(&expected["componentType"]) {
                5120 => DracoComponent::I8,
                5121 => DracoComponent::U8,
                5122 => DracoComponent::I16,
                5123 => DracoComponent::U16,
                5124 => DracoComponent::I32,
                5125 => DracoComponent::U32,
                _ => DracoComponent::F32,
            };
            assert_eq!((attribute.component, attribute.components), (component, number(&expected["components"])), "{name}: {}", attribute.semantic);
            assert!(matches(expected, &attribute.values), "{name}: {}", attribute.semantic);
        }
    }
}

#[test]
fn the_reported_peak_is_the_least_budget_that_decodes() {
    for case in cases() {
        let bytes = base64(case["draco"].as_str().expect("draco"));
        let peak = decode(&bytes, &wanted(&case), &LIMITS).expect("decode").peak;
        assert!(decode(&bytes, &wanted(&case), &DracoLimits { bytes: peak, ..LIMITS }).is_ok());
        assert_eq!(decode(&bytes, &wanted(&case), &DracoLimits { bytes: peak - 1, ..LIMITS }), Err(DracoRefusal::TooLarge));
    }
}

#[test]
fn hostile_streams_are_refused_without_panicking() {
    let limits = DracoLimits { triangles: 1 << 12, points: 1 << 12, bytes: 1 << 22 };
    for case in cases() {
        let bytes = base64(case["draco"].as_str().expect("draco"));
        let wanted = wanted(&case);
        for length in (0..bytes.len()).step_by(bytes.len() / 64 + 1) {
            assert!(decode(&bytes[..length], &wanted, &limits).is_err());
        }
        for at in (0..bytes.len()).step_by(bytes.len() / 200 + 1) {
            for flip in [0x01, 0x80, 0xff] {
                let mut broken = bytes.clone();
                broken[at] ^= flip;
                let _ = decode(&broken, &wanted, &limits);
            }
        }
    }
}

#[test]
fn refusals_are_named() {
    let case = &cases()[0];
    let bytes = base64(case["draco"].as_str().expect("draco"));
    let with = |at: usize, value: u8| {
        let mut changed = bytes.clone();
        changed[at] = value;
        decode(&changed, &[], &LIMITS)
    };
    assert_eq!(decode(b"DRAC", &[], &LIMITS), Err(DracoRefusal::NotDraco));
    assert_eq!(with(5, 1), Err(DracoRefusal::Version { major: 1, minor: 2 }));
    assert_eq!(with(7, 0), Err(DracoRefusal::Unsupported("point cloud")));
    assert_eq!(decode(&bytes, &[("POSITION".into(), 99)], &LIMITS), Err(DracoRefusal::MissingAttribute(99)));
    assert_eq!(decode(&bytes, &[], &DracoLimits { triangles: 0, ..LIMITS }), Err(DracoRefusal::TooLarge));
    assert_eq!(decode(&bytes, &[], &DracoLimits { bytes: 1, ..LIMITS }), Err(DracoRefusal::TooLarge));
}

fn varint(out: &mut Vec<u8>, mut value: usize) {
    while value >= 128 {
        out.push((value % 128) as u8 | 128);
        value /= 128;
    }
    out.push(value as u8);
}

/// 🎰️ A rANS block of 12 bit precision, as `draco-stress.ts` writes it.
fn rans(out: &mut Vec<u8>, symbols: &[u64]) {
    let count = symbols.iter().max().map_or(0, |symbol| *symbol as usize + 1);
    let mut frequency = vec![0u64; count];
    symbols.iter().for_each(|symbol| frequency[*symbol as usize] += 1);
    let mut probability: Vec<u64> = frequency.iter().map(|uses| if *uses > 0 { (uses * 4096 / symbols.len() as u64).max(1) } else { 0 }).collect();
    let most = *probability.iter().max().expect("symbols");
    let first = probability.iter().position(|value| *value == most).expect("symbol");
    probability[first] = probability[first] + 4096 - probability.iter().sum::<u64>();
    let cumulative: Vec<u64> = (0..count).map(|at| probability[..at].iter().sum()).collect();
    let (mut data, mut state) = (Vec::new(), 16384u64);
    for symbol in symbols.iter().rev().map(|symbol| *symbol as usize) {
        while state >= 4 * 256 * probability[symbol] {
            data.push((state % 256) as u8);
            state /= 256;
        }
        state = state / probability[symbol] * 4096 + state % probability[symbol] + cumulative[symbol];
    }
    let rest = state - 16384;
    let extra = usize::from(rest >= 1 << 6) + usize::from(rest >= 1 << 14) + usize::from(rest >= 1 << 22);
    data.extend_from_slice(&(rest + ((extra as u64) << (8 * (extra + 1) - 2))).to_le_bytes()[..=extra]);
    varint(out, count);
    for value in probability {
        match value {
            0 => out.push(3),
            1..=63 => out.push((value << 2) as u8),
            _ => out.extend([(((value & 63) << 2) | 1) as u8, (value >> 6) as u8]),
        }
    }
    varint(out, data.len());
    out.extend(data);
}

/// 🪡️ The hand-written sequential ribbon of `draco-stress.ts`.
fn ribbon(points: usize, compressed: bool) -> Vec<u8> {
    let faces = points - 2;
    let mut out = b"DRACO\x02\x02\x01\x00\x00\x00".to_vec();
    varint(&mut out, faces);
    varint(&mut out, points);
    out.push(u8::from(!compressed));
    let indices = (0..faces).flat_map(|face| [face, face + 1, face + 2]);
    if compressed {
        let mut last = 0i64;
        let symbols: Vec<u64> = indices
            .map(|index| {
                let step = index as i64 - last;
                last = index as i64;
                step.unsigned_abs() * 2 + u64::from(step < 0)
            })
            .collect();
        let tags: Vec<u64> = symbols.iter().map(|symbol| u64::from(64 - symbol.leading_zeros())).collect();
        out.push(0);
        rans(&mut out, &tags);
        let (mut byte, mut used) = (0u8, 0);
        for (symbol, width) in symbols.iter().zip(&tags) {
            for bit in 0..*width {
                byte |= (((symbol >> bit) & 1) as u8) << used;
                used += 1;
                if used == 8 {
                    out.push(byte);
                    (byte, used) = (0, 0);
                }
            }
        }
        if used > 0 {
            out.push(byte);
        }
    } else {
        for index in indices {
            match points {
                ..256 => out.push(index as u8),
                256..65536 => out.extend((index as u16).to_le_bytes()),
                _ => varint(&mut out, index),
            }
        }
    }
    out.extend([1, 1, 0, 9, 3, 0, 0, 0]);
    out.extend((0..points).flat_map(|point| [point as f32, (point % 2) as f32, 0.0]).flat_map(f32::to_le_bytes));
    out
}

#[test]
fn index_width_limits_decode_as_the_reference_does() {
    for case in fixture("sizes.json", "crafted") {
        let (points, compressed) = (number(&case["points"]), case["compressed"].as_bool().expect("compressed"));
        let bytes = ribbon(points, compressed);
        let name = format!("{points} points, compressed {compressed}");
        assert_eq!((bytes.len(), fnv(&bytes)), (number(&case["length"]), case["stream"].as_str().expect("stream").to_string()), "{name}");
        let mesh = decode(&bytes, &[("POSITION".into(), 0)], &LIMITS).unwrap_or_else(|refusal| panic!("{name}: {refusal}"));
        assert_eq!(mesh.points, points, "{name}");
        assert_eq!(fnv(&mesh.indices.iter().flat_map(|index| index.to_le_bytes()).collect::<Vec<_>>()), case["indices"].as_str().expect("indices"), "{name}");
        assert_eq!(fnv(&mesh.attributes[0].values), case["positions"].as_str().expect("positions"), "{name}");
    }
}
