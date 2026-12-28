use crate::commands::set_view_aid::apply;
use semio_s_artifact_raster_raster_editor_session::config::RasterViewAids;
use serde_json::Value;

fn aids(row: &Value) -> RasterViewAids {
    RasterViewAids { rulers: row["rulers"].as_bool().unwrap(), grid: row["grid"].as_bool().unwrap(), grid_spacing: row["gridSpacing"].as_u64().unwrap() as u32, guides: row["guides"].as_bool().unwrap(), snapping: row["snapping"].as_bool().unwrap(), auto_select: row["autoSelect"].as_bool().unwrap() }
}

#[test]
fn view_aid_writes_follow_the_shared_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let before = aids(&fixture["before"]);
    for row in fixture["accepted"].as_array().unwrap() {
        assert_eq!(apply(&before, row["field"].as_str().unwrap(), row["value"].as_str().unwrap()), Some(aids(&row["after"])), "{row}");
    }
    for row in fixture["refused"].as_array().unwrap() {
        assert_eq!(apply(&before, row["field"].as_str().unwrap(), row["value"].as_str().unwrap()), None, "{row}");
    }
}

fn guides(value: &Value) -> Vec<semio_s_artifact_raster_raster_model::RasterGuide> {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

#[test]
fn guide_edits_follow_the_shared_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let before = guides(&fixture["guides"]["before"]);
    let apply = |row: &Value| {
        let index = || row["index"].as_u64().unwrap() as u32;
        match row["edit"].as_str().unwrap() {
            "add" => crate::guides::added(&before, row["axis"].as_str().unwrap(), row["value"].as_f64().unwrap()),
            "move" => crate::guides::moved(&before, index(), row["value"].as_f64().unwrap()),
            _ => crate::guides::removed(&before, index()),
        }
    };
    for row in fixture["guides"]["accepted"].as_array().unwrap() {
        assert_eq!(apply(row), Ok(guides(&row["after"])), "{row}");
    }
    for row in fixture["guides"]["refused"].as_array().unwrap() {
        assert_eq!(apply(row).err(), row["code"].as_str(), "{row}");
    }
}
