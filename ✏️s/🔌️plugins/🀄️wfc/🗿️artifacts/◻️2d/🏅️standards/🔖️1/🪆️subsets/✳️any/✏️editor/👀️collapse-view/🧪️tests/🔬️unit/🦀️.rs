use super::{caption, collapse_view, fit};
use crate::editor::wfc2d::modes::edit::windows::preview::decode_original_fill;
use crate::editor::wfc2d::transient::{packed_cells, Wfc2dTransient};
use crate::Wfc2dSnapshot;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/👀️collapse-view.json")).unwrap()
}

#[test]
fn every_portable_case_projects_the_same_board() {
    let fixture = fixture();
    let document: Wfc2dSnapshot = semio_framework_pack_json::from_json_str(&fixture["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let solved = case["solved"].as_object().unwrap();
        let cells = packed_cells(document.slots.iter().map(|slot| slot.id.as_str()), document.tiles.iter().map(|tile| tile.id.as_str()), |slot| solved.get(slot).and_then(serde_json::Value::as_str));
        let transient = Wfc2dTransient { cells, contradiction: false, source_revision: Vec::new() };
        let mut raw = fixture["run"].clone();
        for (slot, open) in case["rewound"].as_object().into_iter().flatten() {
            raw["open"][slot] = open.clone();
        }
        raw["done"] = case.get("done").cloned().unwrap_or(serde_json::Value::Bool(false));
        let run = decode_original_fill(raw.to_string().as_bytes()).unwrap();
        let view = collapse_view(&document, &transient, case["live"].as_bool().unwrap().then_some(&run));
        let found = serde_json::to_value(&view).unwrap();
        assert_eq!(found["slots"], case["slots"], "{}", case["name"]);
        assert_eq!(found["waveEdges"], case["waveEdges"], "{}", case["name"]);
        for (slot, text) in case["captions"].as_object().unwrap() {
            assert_eq!(caption(view.slot(slot).unwrap(), 40), text.as_str().unwrap(), "{}", case["name"]);
        }
    }
}

#[test]
fn a_line_never_outgrows_its_room() {
    for row in fixture()["room"].as_array().unwrap() {
        assert_eq!(fit(row["text"].as_str().unwrap(), row["room"].as_u64().unwrap() as usize), row["cut"].as_str().unwrap());
    }
}
