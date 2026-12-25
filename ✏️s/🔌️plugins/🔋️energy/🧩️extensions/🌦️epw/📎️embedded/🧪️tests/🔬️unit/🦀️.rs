//! 🧪️ The stored block against the fixture of the independent standard-library reading (ticket script
//! `🐍️weather-embedded-oracle.py`), and against the built-in route of the same Denver file.

use super::*;

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");
const DENVER: &str = include_str!("../../../../../🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw");

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("fixture parses")
}

fn integers(weather: &EmbeddedWeather) -> Vec<Vec<i64>> {
    let snapshot = weather.snapshot().expect("stored block reads");
    COLUMNS.iter().map(|column| snapshot.records.iter().map(|record| scaled((column.read)(record), column.scale).unwrap().unwrap()).collect()).collect()
}

#[test]
fn every_case_is_accepted_or_refused_like_the_independent_reading() {
    for (name, case) in fixture()["cases"].as_object().unwrap() {
        let file = case["file"].as_str().unwrap().as_bytes();
        match (case["code"].as_str(), read(name, file)) {
            (Some(code), Err(refusal)) => {
                assert_eq!(refusal.code(), code, "{name}");
                assert_ne!(refusal.en(), refusal.de(), "{name}");
            }
            (None, Ok(weather)) => {
                assert_eq!(u64::from(weather.hours), case["hours"].as_u64().unwrap(), "{name}");
                assert_eq!(weather.source_sha256, case["sourceSha256"].as_str().unwrap(), "{name}");
                assert_eq!(weather.columns_sha256, case["columnsSha256"].as_str().unwrap(), "{name}");
                assert_eq!(serde_json::to_value(integers(&weather)).unwrap(), case["columns"], "{name}");
                for (key, value) in [("city", &weather.city), ("latitude", &weather.latitude), ("longitude", &weather.longitude), ("elevation", &weather.elevation), ("timeZone", &weather.time_zone)] {
                    assert_eq!(value, case["station"][key].as_str().unwrap(), "{name}");
                }
            }
            (code, result) => panic!("{name}: expected {code:?}, got {:?}", result.map(|weather| weather.hours)),
        }
    }
}

#[test]
fn chunk_boundaries_do_not_change_what_is_read() {
    let file = fixture()["cases"]["one-day"]["file"].as_str().unwrap().to_string();
    let whole = read("day.epw", file.as_bytes()).unwrap();
    for size in [1, 7, 4096] {
        let mut reader = Reader::new("day.epw");
        for chunk in file.as_bytes().chunks(size) {
            reader.push(chunk).unwrap();
        }
        assert_eq!(reader.finish().unwrap(), whole, "{size}");
    }
}

#[test]
fn columns_deflated_by_zlib_read_and_damaged_ones_are_refused() {
    let fixture = fixture();
    let name = fixture["zlib"]["case"].as_str().unwrap();
    let weather = read(name, fixture["cases"][name]["file"].as_str().unwrap().as_bytes()).unwrap();
    let zlib: Vec<Vec<u8>> = fixture["zlib"]["columns"].as_array().unwrap().iter().map(|column| semio_framework_io_base64::base64_standard_decode(column.as_str().unwrap()).unwrap()).collect();
    assert_eq!(EmbeddedWeather { columns: zlib, ..weather.clone() }.snapshot().unwrap(), weather.snapshot().unwrap());
    let changed = |edit: &dyn Fn(&mut Vec<Vec<u8>>)| {
        let mut columns = weather.columns.clone();
        edit(&mut columns);
        EmbeddedWeather { columns, ..weather.clone() }
    };
    for damaged in [
        changed(&|columns| columns[5] = columns[6].clone()),
        changed(&|columns| columns[5].truncate(columns[5].len() - 4)),
        changed(&|columns| columns[5] = vec![0; MAXIMUM_COLUMN_BYTES + 1]),
        changed(&|columns| {
            columns.pop();
        }),
        EmbeddedWeather { hours: 8784 + 24, ..weather.clone() },
        EmbeddedWeather { hours: weather.hours + 24, ..weather.clone() },
    ] {
        assert_eq!(damaged.snapshot(), Err(Refusal::Damaged));
    }
}

#[test]
fn an_incompressible_column_of_a_leap_year_fits_one_block() {
    let fixture = fixture();
    let mut seed = 1_u32;
    for (row, width) in fixture["worstCase"]["columns"].as_array().unwrap().iter().zip([2_usize, 4]) {
        let raw: Vec<u8> = (0..MAXIMUM_HOURS * width)
            .map(|_| {
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                (seed >> 24) as u8
            })
            .collect();
        seed = 1;
        let stored = deflated("direct normal radiation", &raw).expect("fits");
        assert_eq!(stored.len() as u64, row["storedBytes"].as_u64().unwrap());
    }
    let oversize = vec![0x90_u8; MAXIMUM_COLUMN_BYTES];
    assert!(deflated("direct normal radiation", &oversize).is_ok(), "a repetitive block shrinks");
    let told = Refusal::ColumnTooLarge { column: "direct normal radiation", bytes: 70_000 };
    assert_ne!(told.en(), told.de());
}

#[test]
fn the_denver_year_is_stored_digit_for_digit_and_stays_under_the_envelope() {
    let denver = &fixture()["denver"];
    let weather = read("denver.epw", DENVER.as_bytes()).unwrap();
    assert_eq!(u64::from(weather.hours), denver["hours"].as_u64().unwrap());
    assert_eq!(weather.source_sha256, denver["sourceSha256"].as_str().unwrap());
    assert_eq!(weather.columns_sha256, denver["columnsSha256"].as_str().unwrap());
    assert_eq!(weather.columns.iter().map(Vec::len).sum::<usize>() as u64, denver["storedBytes"].as_u64().unwrap());
    for (column, expected) in weather.columns.iter().zip(denver["columns"].as_array().unwrap()) {
        assert_eq!(column.len() as u64, expected["storedBytes"].as_u64().unwrap(), "{}", expected["name"]);
    }
    let (headline, summary) = (weather.headline().unwrap(), crate::summarize(&crate::parse(DENVER).unwrap()).unwrap());
    assert_eq!((headline.first_month_day, headline.last_month_day), (summary.first_month_day, summary.last_month_day));
    assert!((headline.mean_dry_bulb_c - summary.mean_dry_bulb_c).abs() < 1e-9);
    assert_eq!((headline.minimum_dry_bulb_c, headline.maximum_dry_bulb_c), (summary.minimum_dry_bulb_c, summary.maximum_dry_bulb_c));
    for (column, expected) in integers(&weather).iter().zip(denver["columns"].as_array().unwrap()) {
        assert_eq!(column.iter().sum::<i64>(), expected["sum"].as_i64().unwrap(), "{}", expected["name"]);
        assert_eq!(column.iter().min().copied(), expected["minimum"].as_i64(), "{}", expected["name"]);
        assert_eq!(column.iter().max().copied(), expected["maximum"].as_i64(), "{}", expected["name"]);
    }
}

#[test]
fn a_run_sees_the_same_weather_as_from_the_file_itself() {
    let weather = read("denver.epw", DENVER.as_bytes()).unwrap();
    let mut original = crate::parse(DENVER).unwrap();
    original.records.iter_mut().for_each(|record| record.snow_depth_mm = 0.0);
    assert_eq!(crate::from_snapshot(&weather.snapshot().unwrap()).unwrap(), original);
}
