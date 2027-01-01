//! 👆️ The layout inputs that can change the target under an idle pointer.

use super::{Nest2dConfig, Nest2dPlacement};
use crate::inferences::linear::Nest2dLinearResult;
use crate::schema::snapshot::linear_result_identity;
use semio_framework_hash::Sha256;
use std::fmt::Write;

fn text(hash: &mut Sha256, value: &str) {
    hash.update(&(value.len() as u64).to_be_bytes());
    hash.update(value.as_bytes());
}

fn number(hash: &mut Sha256, value: f64) {
    hash.update(&(if value == 0.0 { 0 } else { value.to_bits() }).to_be_bytes());
}

pub(super) fn revision(base: [u8; 32], config: &Nest2dConfig, selection: &[String], sheets: &[Nest2dPlacement], linear: Option<&Nest2dLinearResult>) -> String {
    let mut hash = Sha256::new();
    hash.update(b"semio.nest.pointer-geometry.v1\0");
    hash.update(&base);
    text(&mut hash, &config.active_tool);
    for value in [config.camera_x, config.camera_y, config.camera_zoom] {
        number(&mut hash, value);
    }
    hash.update(&(selection.len() as u64).to_be_bytes());
    for id in selection {
        text(&mut hash, id);
    }
    if let Some(result) = linear {
        hash.update(&[1]);
        text(&mut hash, &linear_result_identity(&result.placements, &result.unplaced));
    } else {
        hash.update(&[0]);
        hash.update(&(sheets.len() as u64).to_be_bytes());
        for row in sheets {
            text(&mut hash, &row.part_id);
            hash.update(&row.copy.to_be_bytes());
            text(&mut hash, &row.stock_id);
            hash.update(&row.stock_copy.to_be_bytes());
            for value in [row.pose.x, row.pose.y, row.pose.angle] {
                number(&mut hash, value);
            }
            hash.update(&[u8::from(row.pose.mirrored), u8::from(row.pinned)]);
        }
    }
    let mut key = String::with_capacity(64);
    for byte in hash.finalize() {
        write!(key, "{byte:02x}").expect("writing to String");
    }
    key
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};

    #[test]
    fn layout_witness_changes_with_hit_geometry_and_ignores_hover() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/hover-geometry.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let config = Nest2dConfig {
                active_tool: case["tool"].as_str().unwrap().into(),
                camera_x: case["camera"][0].as_f64().unwrap(),
                camera_y: case["camera"][1].as_f64().unwrap(),
                camera_zoom: case["camera"][2].as_f64().unwrap(),
                ..Default::default()
            };
            let selection: Vec<String> = serde_json::from_value(case["selection"].clone()).unwrap();
            let sheets: Vec<Nest2dPlacement> = from_json_str(&case["sheet"].to_string(), JsonMemberPolicy::Reject).unwrap();
            let linear = if case["linear"].is_null() { None } else {
                Some(from_json_str(&case["linear"].to_string(), JsonMemberPolicy::Reject).unwrap())
            };
            let actual = revision([u8::try_from(case["revisionByte"].as_u64().unwrap()).unwrap(); 32], &config, &selection, &sheets, linear.as_ref());
            assert_eq!(actual, case["digest"].as_str().unwrap(), "{}", case["id"].as_str().unwrap());
        }
    }
}
