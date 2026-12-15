//! 🔁️ Native execution of the shared role residency admission and plan vector.
use super::*;
fn apps(fixture: &serde_json::Value) -> Vec<RoleResidencyApp> {
    fixture["apps"].as_array().unwrap().iter().map(|app| RoleResidencyApp { id: app["id"].as_str().unwrap().into(), role: app["role"].as_str().unwrap().into(), coordinate: app["coordinate"].as_str().unwrap().into() }).collect()
}
fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}
#[test]
fn admission_matches_the_shared_vector() {
    let fixture = fixture();
    let apps = apps(&fixture);
    for law in fixture["admission"].as_array().unwrap() {
        let admitted = admit_role_residency(fixture["owner"].as_str().unwrap(), &apps, &law["payload"]);
        match law["code"].as_str() {
            Some(code) => assert_eq!(admitted, Err(code.to_string()), "{law}"),
            None => assert_eq!(admitted, Ok(law["payload"]["coordinate"].as_str().unwrap().to_string()), "{law}"),
        }
    }
}
#[test]
fn plans_match_the_shared_vector() {
    let fixture = fixture();
    let apps = apps(&fixture);
    for law in fixture["plans"].as_array().unwrap() {
        let declared: Vec<String> = law["declared"].as_array().unwrap().iter().map(|coordinate| coordinate.as_str().unwrap().into()).collect();
        let capabilities = &law["capabilities"];
        let plan = plan_role_switch(&apps, &declared, capabilities["inPlace"].as_bool().unwrap(), capabilities["overlap"].as_bool().unwrap(), law["current"].as_str().unwrap(), law["target"].as_str().unwrap());
        match law["code"].as_str() {
            Some(code) => assert_eq!(plan, Err(code), "{law}"),
            None => {
                let (path, cost) = plan.unwrap();
                let expected_path = match law["path"].as_str().unwrap() {
                    "in-place" => RoleSwitchPath::InPlace,
                    "overlapped-succession" => RoleSwitchPath::OverlappedSuccession,
                    _ => RoleSwitchPath::Succession,
                };
                assert_eq!(path, expected_path, "{law}");
                let expected = &law["cost"];
                assert_eq!(cost.guest_turns_min as u64, expected["guestTurnsMin"].as_u64().unwrap(), "{law}");
                assert_eq!(cost.guest_turns_max.map(u64::from), expected["guestTurnsMax"].as_u64(), "{law}");
                assert_eq!((cost.instances as u64, cost.transfers as u64), (expected["instances"].as_u64().unwrap(), expected["transfers"].as_u64().unwrap()), "{law}");
            }
        }
    }
}
#[test]
fn in_place_cost_holds_the_tight_ceiling() {
    let ceiling = &fixture()["ceiling"]["inPlace"];
    assert!(u64::from(IN_PLACE_ROLE_SWITCH_COST.guest_turns_max.unwrap()) <= ceiling["guestTurnsMax"].as_u64().unwrap());
    assert_eq!(u64::from(IN_PLACE_ROLE_SWITCH_COST.instances), ceiling["instances"].as_u64().unwrap());
    assert_eq!(u64::from(IN_PLACE_ROLE_SWITCH_COST.transfers), ceiling["transfers"].as_u64().unwrap());
    assert!(SUCCESSION_ROLE_SWITCH_COST.guest_turns_min > IN_PLACE_ROLE_SWITCH_COST.guest_turns_max.unwrap());
}
