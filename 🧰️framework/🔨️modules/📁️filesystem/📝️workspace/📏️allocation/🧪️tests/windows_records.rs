use super::*;
use serde_json::Value;

fn fixture() -> Value { serde_json::from_str(include_str!("windows-allocation.json")).unwrap() }

#[test]
fn bound_windows_streams_match_portable_allocation_cases() {
    for case in fixture()["streams"].as_array().unwrap() {
        let rows = case["rows"].as_array().unwrap();
        let mut wire = Vec::<u8>::new();
        for (index,row) in rows.iter().enumerate() {
            let name = row["nameUnits"].as_u64().unwrap() as usize * 2;
            let span = (24 + name).next_multiple_of(8);
            let next = row["next"].as_u64().map(|value| value as u32).unwrap_or_else(||
                if index + 1 == rows.len() { 0 } else { span as u32 });
            wire.extend(next.to_le_bytes());
            wire.extend((row["nameBytes"].as_u64().unwrap_or(name as u64) as u32).to_le_bytes());
            wire.extend(row["size"].as_i64().unwrap().to_le_bytes());
            wire.extend(row["bytes"].as_i64().unwrap().to_le_bytes());
            wire.resize(wire.len() + span - 24, 0);
        }
        if let Some(size) = case["cut"].as_u64() { wire.truncate(size as usize); }
        assert_eq!(stream_bytes(&wire).ok(), case["expected"].as_u64(), "{}", case["name"]);
    }
}

#[test]
fn windows_standard_record_rejects_unsettled_values() {
    for row in fixture()["standard"].as_array().unwrap() {
        let mut aligned = [0u64; 3];
        aligned[0] = row["allocation"].as_i64().unwrap() as u64;
        aligned[1] = row["size"].as_i64().unwrap() as u64;
        aligned[2] = row["links"].as_u64().unwrap() | row["pending"].as_u64().unwrap() << 32
            | row["directory"].as_u64().unwrap() << 40;
        let record = standard(bytes(&aligned));
        assert_eq!(record.is_ok(), row["valid"].as_bool().unwrap(), "{row}");
        if let Ok(record) = record {
            assert_eq!(Some(record.size), row["size"].as_u64());
            assert_eq!(Some(record.allocation), row["allocation"].as_u64());
            assert_eq!(Some(record.links), row["links"].as_u64());
            assert_eq!(record.directory, row["directory"] == 1);
        }
    }
}
