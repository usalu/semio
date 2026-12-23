//! 🧪️ The shared cell fixtures: the compact domain codec, wrapping neighbours and marquee cells, replayed by `🧪️tests/🟦️.ts` too.

use super::*;

fn fixtures() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🎞️cells.json")).expect("cell fixtures parse")
}

fn number(value: &serde_json::Value) -> u32 {
    value.as_u64().expect("a number") as u32
}

fn pair(value: &serde_json::Value) -> (f64, f64) {
    (value[0].as_f64().unwrap(), value[1].as_f64().unwrap())
}

fn grid(case: &serde_json::Value) -> Grid2dSnapshot {
    Grid2dSnapshot { width: number(&case["width"]), height: number(&case["height"]), cell_width: case["cellWidth"].as_f64().unwrap_or(1.0), cell_height: case["cellHeight"].as_f64().unwrap_or(1.0), periodic_x: case["periodicX"].as_bool().unwrap_or(false), periodic_y: case["periodicY"].as_bool().unwrap_or(false), ..Default::default() }
}

fn pattern_set(tiles: usize, members: &serde_json::Value) -> wfc::bitset::PatternSet {
    let mut set = wfc::bitset::PatternSet::new_empty(tiles);
    for member in members.as_array().unwrap() {
        set.set(wfc::ids::PatternId::from_index(number(member) as usize), true);
    }
    set
}

#[test]
fn domains_encode_to_the_committed_records_and_decode_back() {
    for case in fixtures()["domains"].as_array().unwrap() {
        let tiles = number(&case["tiles"]) as usize;
        let sets: Vec<(u32, wfc::bitset::PatternSet)> = case["cells"].as_array().unwrap().iter().map(|cell| (number(&cell["index"]), pattern_set(tiles, &cell["tiles"]))).collect();
        let (encoding, records) = encode_domains(tiles, sets.iter().map(|(index, set)| (*index, set)));
        assert_eq!((encoding, records.as_str()), (case["encoding"].as_str().unwrap(), case["records"].as_str().unwrap()), "{}", case["id"]);
        let decoded = decode_domains(encoding, tiles, &records);
        for cell in case["cells"].as_array().unwrap() {
            let members: Vec<u32> = cell["tiles"].as_array().unwrap().iter().map(number).collect();
            let full = CellDomain::full(tiles);
            assert_eq!(decoded.get(&number(&cell["index"])).unwrap_or(&full).tiles, members, "{}", case["id"]);
        }
    }
}

#[test]
fn a_block_past_the_mask_ceiling_keeps_counts_and_decided_tiles() {
    let tiles = 200;
    let mut narrowed = wfc::bitset::PatternSet::new_empty(tiles);
    narrowed.set(wfc::ids::PatternId::from_index(42), true);
    let (encoding, records) = encode_domains(tiles, (0..16_384).map(|index| (index, &narrowed)));
    assert_eq!(encoding, ENCODING_COUNT);
    assert!(records.len() <= MAXIMUM_MASK_BYTES);
    assert_eq!(decode_domains(encoding, tiles, &records)[&16_383].decided(), Some(42));
}

#[test]
fn neighbours_wrap_only_on_periodic_axes() {
    for case in fixtures()["neighbours"].as_array().unwrap() {
        let document = grid(case);
        let (x, y) = (number(&case["cell"][0]), number(&case["cell"][1]));
        for direction in WfcDirection2d::ALL {
            let token = crate::standards::v1::subsets::any::io::text::snapshot::direction_token(direction);
            let expected = &case["expected"][token];
            assert_eq!(neighbour(&document, x, y, direction), (!expected.is_null()).then(|| (number(&expected[0]), number(&expected[1]))), "{} {token}", case["id"]);
        }
    }
}

#[test]
fn a_marquee_takes_every_cell_it_touches() {
    for case in fixtures()["rects"].as_array().unwrap() {
        let expected: Vec<(u32, u32)> = case["expected"].as_array().unwrap().iter().map(|cell| (number(&cell[0]), number(&cell[1]))).collect();
        assert_eq!(cells_in_rect(&grid(case), pair(&case["from"]), pair(&case["to"])), expected, "{}", case["id"]);
    }
}

#[test]
fn every_mosaic_slot_is_hit_at_its_centre_and_slots_do_not_overlap() {
    for count in 1..=16 {
        for slot in 0..count {
            let [x, y, width, height] = mosaic_slot(count, slot);
            assert_eq!(mosaic_hit(count, x + width / 2.0, y + height / 2.0), Some(slot));
        }
    }
}

#[test]
fn a_collapse_scope_round_trips_and_an_empty_one_means_the_whole_grid() {
    assert_eq!(decode_scope(&encode_scope(&[0, 5, 17])), Some(vec![0, 5, 17]));
    assert_eq!(decode_scope(""), None);
}

/// ⏱️ A tick on a 128×128 grid writes only the records of the cells that changed, and equals a rebuild.
#[test]
fn a_tick_touches_only_the_changed_cells() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎞️ticks.json")).expect("tick fixture");
    let tiles = fixture["tiles"].as_u64().expect("tiles") as usize;
    let mut records = DomainRecords::new(tiles);
    let mut rebuilt = BTreeMap::new();
    for step in fixture["steps"].as_array().expect("steps") {
        let cell = step["cell"].as_u64().expect("cell") as u32;
        let mut set = wfc::bitset::PatternSet::new_empty(tiles);
        for member in step["tiles"].as_array().expect("members") {
            set.set(wfc::ids::PatternId::from_index(member.as_u64().expect("member") as usize), true);
        }
        assert_eq!(records.set(cell, &set), step["changed"].as_bool().expect("changed"), "cell {cell}");
        rebuilt.insert(cell, set);
        assert_eq!(records.decided() as u64, step["decided"].as_u64().expect("decided"), "cell {cell}");
        let (encoding, encoded) = records.encode();
        assert_eq!(decode_domains(encoding, tiles, &encoded).len() as u64, step["recorded"].as_u64().expect("recorded"), "cell {cell}");
        assert_eq!((encoding, encoded), encode_domains(tiles, rebuilt.iter().map(|(index, set)| (*index, set))), "cell {cell}");
    }
}
