//! 🧪 Mixed placement candidate tests; mount beside the neutral fixture.

use super::*;
use serde_json::Value;

fn ring(value: &Value) -> Vec<[f64;3]> {
    value.as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap(),p[1].as_f64().unwrap(),p[2].as_f64().unwrap()]).collect()
}

#[test]
fn neutral_fixture_and_authored_refusal() {
    let fixture: Value=serde_json::from_str(include_str!("mixed-opening.fixture.json")).unwrap();
    let host=ring(&fixture["host"]);
    let window=Opening { id:10,family:OpeningFamily::Window,area_m2:1.0,height_m:1.0,sill_m:1.0,vertices_m:&[] };
    let door=Opening { id:20,family:OpeningFamily::Door,area_m2:2.0,height_m:2.0,sill_m:0.0,vertices_m:&[] };
    let mixed=place_mixed(&host,&[window],&[door]).unwrap();
    assert_eq!(mixed[0].polygon,ring(&fixture["expected"][0]["polygon"]));
    assert_eq!(mixed[1].polygon,ring(&fixture["expected"][1]["polygon"]));
    assert_eq!(place_mixed(&host,&[window],&[]).unwrap()[0].polygon,ring(&fixture["windowOnly"]));
    let shared_id=Opening { id:window.id,..door };
    let placed=place_mixed(&host,&[window],&[shared_id]).unwrap();
    assert_eq!((placed[0].family,placed[0].id),(OpeningFamily::Window,window.id));
    assert_eq!((placed[1].family,placed[1].id),(OpeningFamily::Door,window.id));
    assert_eq!(place_mixed(&host,&[window,window],&[door]),Err(PlacementError::Duplicate(OpeningFamily::Window,window.id)));
    let authored=ring(&fixture["expected"][1]["polygon"]);
    let preserved=Opening { vertices_m:&authored,..door };
    assert_eq!(place_mixed(&host,&[window],&[preserved]).unwrap()[1].polygon,authored);
    let overlap=ring(&fixture["overlapDoor"]);
    let invalid=Opening { area_m2:4.0,vertices_m:&overlap,..door };
    assert_eq!(place_mixed(&host,&[window],&[invalid]),Err(PlacementError::Overlap(10,20)));
}
