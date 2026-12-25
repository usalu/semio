//! 🧪️ One arrangement is one batch that applies cleanly and carries windows, loads and thermostats along.

use super::*;
use crate::model::Model;
use protocol::{ColdMutation as _, Mutation as _};

fn apply(snapshot: &EnergyModelSnapshot, steps: &[EnergyModelMutation]) -> EnergyModelSnapshot {
    steps.iter().fold(snapshot.clone(), |next, step| {
        let outcome = step.diff(&next);
        assert!(outcome.messages().iter().all(|message| message.code.0.as_str() == "mutation.cascade"), "{:?}", outcome.messages());
        protocol::apply_diff_cold(outcome.diff(), &next).expect("diff applies")
    })
}

fn one_room() -> EnergyModelSnapshot {
    let mut snapshot = EnergyModelSnapshot::from_model(&Model::default()).expect("empty model");
    for family in ["materials", "constructions", "zones"] {
        let steps = catalogue::create(&snapshot.model.read(), family, "", "").expect(family);
        snapshot = apply(&snapshot, &steps);
    }
    let zone = catalogue::ids(&snapshot.model.read(), "zones").next().unwrap().to_string();
    for family in ["surfaces", "fenestrations", "people", "lighting", "thermostats"] {
        let parent = if family == "fenestrations" { catalogue::ids(&snapshot.model.read(), "surfaces").next().unwrap().to_string() } else { zone.clone() };
        let steps = catalogue::create(&snapshot.model.read(), family, "", &parent).expect(family);
        snapshot = apply(&snapshot, &steps);
    }
    snapshot
}

#[test]
fn a_copy_carries_windows_loads_and_thermostats() {
    let snapshot = one_room();
    let zone = catalogue::ids(&snapshot.model.read(), "zones").next().unwrap();
    let (steps, message) = arrange_steps(&snapshot.model.read(), zone, &Arrangement::Array { count: 2, offset: [20.0, 0.0, 0.0] }, &[], Locale::De).expect("arranged");
    assert!(message.starts_with("2 Zonen"));
    let next = apply(&snapshot, &steps);
    let view = next.model.read();
    for family in ["zones", "surfaces", "fenestrations", "people", "lighting", "thermostats"] {
        assert_eq!(catalogue::count(&view, family), 3, "{family}");
    }
    assert_eq!(catalogue::count(&view, "constants"), catalogue::count(&snapshot.model.read(), "constants"), "schedules are shared");
    let zones: std::collections::BTreeSet<u64> = (0..3).filter_map(|index| catalogue::row(&view, "thermostats", index)).filter_map(|row| catalogue::value_of(&row, "zone_id").and_then(DslValue::as_u64)).collect();
    assert_eq!(zones.len(), 3, "each zone has its own thermostat");
}

#[test]
fn the_selection_names_the_zone() {
    let snapshot = one_room();
    let surface = catalogue::ids(&snapshot.model.read(), "surfaces").next().unwrap();
    let (steps, _) = arrange_steps(&snapshot.model.read(), 0, &Arrangement::Copy { offset: [0.0, 20.0, 0.0] }, &[surface], Locale::En).expect("arranged");
    assert_eq!(catalogue::count(&apply(&snapshot, &steps).model.read(), "zones"), 2);
    assert!(arrange_steps(&snapshot.model.read(), 0, &Arrangement::Copy { offset: [0.0, 20.0, 0.0] }, &[], Locale::En).is_err());
}
