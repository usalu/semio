//! 🧪️ Header-size classification and malformed precedence.
use super::*;

#[test]
fn carrier_extent_and_pack_limit_are_distinct() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️limits.json")).unwrap();
    let limit = fixture["limit"].as_u64().unwrap() as usize;
    for row in fixture["cases"].as_array().unwrap() {
        let id = row["idBytes"].as_u64().unwrap() as usize;
        let pack = row["packBytes"].as_u64().unwrap() as usize;
        let extent = (SOURCE_CARRIER_HEADER_BYTES + id + pack).checked_add_signed(row["extentDelta"].as_i64().unwrap() as isize).unwrap();
        let mut header = [0; SOURCE_CARRIER_HEADER_BYTES];
        header[..5].copy_from_slice(b"SBRP\x01");
        if row["magic"].as_bool() == Some(false) { header[0] = 0; }
        header[5] = row["unit"].as_u64().unwrap_or(2) as u8;
        header[6] = row["frame"].as_u64().unwrap_or(2) as u8;
        header[7..9].copy_from_slice(&(id as u16).to_le_bytes());
        header[9..13].copy_from_slice(&(pack as u32).to_le_bytes());
        let prefix = row["prefixBytes"].as_u64().unwrap_or(SOURCE_CARRIER_HEADER_BYTES as u64) as usize;
        let result = parse_header(&header[..prefix], extent, limit);
        match row["result"].as_str().unwrap() {
            "ok" => assert_eq!(result.unwrap().pack_bytes, pack, "{}", row["name"]),
            "pack-limit" => assert_eq!(result, Err(Refusal::PackLimit { bytes: pack, maximum: limit }), "{}", row["name"]),
            "encoding" => assert_eq!(result, Err(Refusal::Encoding), "{}", row["name"]),
            "unit" => assert_eq!(result, Err(Refusal::Unit), "{}", row["name"]),
            "frame" => assert_eq!(result, Err(Refusal::Frame), "{}", row["name"]),
            _ => panic!("unknown fixture result"),
        }
    }
}
