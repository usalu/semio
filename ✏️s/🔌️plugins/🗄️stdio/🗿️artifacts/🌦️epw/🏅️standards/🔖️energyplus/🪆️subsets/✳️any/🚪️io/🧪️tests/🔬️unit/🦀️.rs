use crate::standards::energyplus::subsets::any::schema::snapshot::EPW_RECORD_FIELD_COUNT;
use crate::standards::energyplus::subsets::any::io::{parse_record_line};
use crate::standards::energyplus::subsets::any::io::*;

const REAL_FIXTURE: &str = include_str!("../../../🖼️assets/🎬️demo/🧪️example/🌦️.epw");

#[semio_framework_async_macros::async_test]
async fn sniffs_and_parses_a_real_shaped_location_line() {
    let line = "LOCATION,Hannover,Niedersachsen,DEU,semio-fixture,10238,52.37,9.74,1.0,55.0";
    assert!(sniff_real_bytes(line.as_bytes()));
    let loc = parse_location_line(line).expect("parse");
    assert_eq!(loc.city, "Hannover");
    assert_eq!(loc.latitude, "52.37");
    assert_eq!(loc.elevation, "55.0");
}

#[semio_framework_async_macros::async_test]
async fn rejects_a_short_location_line() {
    assert!(parse_location_line("LOCATION,Hannover").is_err());
}

#[semio_framework_async_macros::async_test]
async fn validates_data_period_counts_without_integer_wrap() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧫️fixtures/data-period-counts.json")).unwrap();
    let original = REAL_FIXTURE.lines().find(|line| line.starts_with("DATA PERIODS,")).unwrap();
    for row in rows {
        let header = row["header"].as_str().unwrap();
        let input = REAL_FIXTURE.replacen(original, header, 1);
        assert_eq!(decode_epw(&input).is_ok(), row["accepted"].as_bool().unwrap(), "{header}");
    }
}

#[semio_framework_async_macros::async_test]
async fn rejects_a_record_with_the_wrong_column_count() {
    assert!(parse_record_line("2026,1,15,1,0").is_err());
}

#[semio_framework_async_macros::async_test]
async fn decodes_the_real_fixture_with_all_24_records_and_35_columns() {
    let snap = decode_epw(REAL_FIXTURE).expect("decode real fixture");
    assert_eq!(snap.location.city, "Hannover");
    assert_eq!(snap.location.latitude, "52.37");
    assert_eq!(snap.location.time_zone, "1.0");
    assert_eq!(snap.location.elevation, "55.0");
    assert_eq!(snap.records.len(), 24, "fixture is one full day, hour-ending 1..24");
    for (i, r) in snap.records.iter().enumerate() {
        assert_eq!(r.hour, (i + 1).to_string(), "hour column must run 1..24 in order");
        assert_eq!(r.fields().len(), EPW_RECORD_FIELD_COUNT);
    }
    assert_eq!(snap.data_periods.records_per_hour, 1);
    assert_eq!(snap.data_periods.periods.len(), 1);
    assert_eq!(snap.data_periods.periods[0].name, "Data");
}

//#region 🔖️CodecRetentionLaw
/// 🔁️ decode→encode is byte-preserving on the real W0 fixture
/// (`✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌦️epw/🏅️standards/🔖️energyplus/🪆️subsets/✳️any/🖼️assets/🎬️demo/🧪️example/🌦️.epw`,
/// verified upstream by `verify_epw.py`): all 24 records × 35 columns exact, all 8 header
/// lines exact, byte-for-byte incl. CRLF.
#[semio_framework_async_macros::async_test]
async fn codec_retention_law() {
    let snap = decode_epw(REAL_FIXTURE).expect("decode real fixture");
    let reencoded = encode_epw(&snap);
    assert_eq!(reencoded, REAL_FIXTURE, "decode->encode must be byte-preserving on the real W0 fixture");

    let reparsed = decode_epw(&reencoded).expect("re-decode");
    assert_eq!(reparsed, snap, "re-parsing the re-encoded text must yield the identical snapshot");
}

#[semio_framework_async_macros::async_test]
async fn codec_retains_all_header_and_record_fields() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/semantic-retention.json")).unwrap();
    let headers = fixture["headers"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect::<Vec<_>>();
    let records = fixture["records"].as_array().unwrap().iter().map(|row| row.as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect::<Vec<_>>()).collect::<Vec<_>>();
    assert_eq!(headers.len(), 8);
    assert!(records.iter().all(|row| row.len() == EPW_RECORD_FIELD_COUNT));
    let rows = headers.iter().map(|line| line.to_string()).chain(records.iter().map(|row| row.join(","))).collect::<Vec<_>>();
    for variant in fixture["inputs"].as_array().unwrap() {
        let name = variant["name"].as_str().unwrap();
        let endings = variant["endings"].as_array().unwrap();
        let mut input = String::new();
        if variant["bom"].as_bool().unwrap() { input.push('\u{feff}'); }
        for (index, row) in rows.iter().enumerate() {
            input.push_str(row);
            if index + 1 < rows.len() || variant["finalNewline"].as_bool().unwrap() {
                input.push_str(endings[index % endings.len()].as_str().unwrap());
            }
        }
        assert!(sniff_real_bytes(input.as_bytes()), "{name}");
        let snapshot = decode_epw(&input).unwrap_or_else(|error| panic!("{name}: {error}"));
        let encoded = encode_epw(&snapshot);
        assert_eq!(encoded, rows.join("\r\n") + "\r\n", "{name}");
        assert_eq!(decode_epw(&encoded).unwrap(), snapshot, "{name}");
    }
}
//#endregion 🔖️CodecRetentionLaw

#[test]
fn canonical_writer_resumes_at_every_bounded_turn() {
    use semio_s_artifact_stdio_epw_snapshot::standards::energyplus::subsets::any::io::natural::EpwWriter;
    use std::fmt::{self, Write};
    struct Refuse;
    impl Write for Refuse { fn write_str(&mut self, _: &str) -> fmt::Result { Err(fmt::Error) } }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/semantic-retention.json")).unwrap();
    let mut lines = fixture["headers"].as_array().unwrap().iter().map(|line| line.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    for row in fixture["records"].as_array().unwrap() { lines.push(row.as_array().unwrap().iter().map(|field| field.as_str().unwrap()).collect::<Vec<_>>().join(",")); }
    let expected = lines.join("\r\n") + "\r\n";
    let snapshot = decode_epw(&expected).unwrap();
    for budget in [4, 5, 17] {
        let mut writer = EpwWriter::new(&snapshot);
        assert!(writer.advance(&mut Refuse, budget).is_err());
        let mut output = String::new();
        let mut turns = 0;
        while !writer.is_done() {
            let before = output.len();
            let written = writer.advance(&mut output, budget).unwrap();
            assert_eq!(output.len() - before, written);
            assert!(written <= budget);
            turns += 1;
            assert!(turns < 10000);
        }
        assert_eq!(output, expected);
        assert_eq!(writer.advance(&mut output, budget).unwrap(), 0);
    }
}

#[test]
fn canonical_writer_owned_position_lends_stable_tokens_and_rejects_another_source() {
    use semio_s_artifact_stdio_epw_snapshot::standards::energyplus::subsets::any::io::natural::EpwWriterPosition;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/semantic-retention.json")).unwrap();
    let mut lines = fixture["headers"].as_array().unwrap().iter().map(|line| line.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    for row in fixture["records"].as_array().unwrap() { lines.push(row.as_array().unwrap().iter().map(|field| field.as_str().unwrap()).collect::<Vec<_>>().join(",")); }
    let expected = lines.join("\r\n") + "\r\n";
    let snapshot = Box::new(decode_epw(&expected).unwrap());
    let other = decode_epw(&expected).unwrap();
    let mut position = EpwWriterPosition::new(&snapshot);
    assert!(position.token(&other).is_err());
    assert!(position.complete_token(&other).is_err());
    let mut output = String::new();
    while let Some(token) = position.token(&snapshot).unwrap() {
        let address = token.as_ptr();
        assert_eq!(position.token(&snapshot).unwrap().unwrap().as_ptr(), address);
        output.push_str(token);
        position.complete_token(&snapshot).unwrap();
    }
    assert_eq!(output, expected);
    assert!(position.complete_token(&snapshot).is_err());
}

#[test]
fn canonical_writer_groups_tokens_in_bounded_staging() {
    use semio_s_artifact_stdio_epw_snapshot::standards::energyplus::subsets::any::io::natural::{EpwCaptureBuffer, EpwWriterPosition};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/semantic-retention.json")).unwrap();
    let mut lines = fixture["headers"].as_array().unwrap().iter().map(|line| line.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    for row in fixture["records"].as_array().unwrap() { lines.push(row.as_array().unwrap().iter().map(|field| field.as_str().unwrap()).collect::<Vec<_>>().join(",")); }
    let original = lines.join("\r\n") + "\r\n";
    let mut snapshot = decode_epw(&original).unwrap();
    let records = snapshot.records.clone();
    let record_lines = lines[8..10].to_vec();
    for _ in 0..20 { snapshot.records.extend(records.iter().cloned()); lines.extend(record_lines.iter().cloned()); }
    let expected = lines.join("\r\n") + "\r\n";
    let snapshot = Box::new(snapshot);
    let mut position = EpwWriterPosition::new(&snapshot);
    let mut buffer = EpwCaptureBuffer::default();
    let mut output = String::new();
    while !position.is_done(&snapshot).unwrap() {
        if buffer.is_full() { output.push_str(buffer.text()); buffer.clear(); }
        buffer.fill(&mut position, &snapshot).unwrap();
    }
    output.push_str(buffer.text());
    assert_eq!(output, expected);
}

#[path = "🧪️capture.rs"]
mod capture;
