use super::*;
use protocol::Mutation as _;
use protocol::{ColdMutation as _, SemanticMutation as _};

fn number(value: &serde_json::Value) -> u32 {
    value.as_u64().unwrap() as u32
}

fn rows(value: &serde_json::Value) -> Vec<(u32, u32, u32)> {
    value.as_array().unwrap().iter().map(|row| (number(&row[0]), number(&row[1]), number(&row[2]))).collect()
}

fn document(case: &serde_json::Value) -> BitmapSnapshot {
    let mut snapshot = BitmapSnapshot::reference_scene();
    snapshot.output.width = 4;
    snapshot.output.height = 3;
    while snapshot.input.palette.len() < 3 {
        snapshot.input.palette.push(crate::schema::snapshot::BitmapColor::opaque(200, 0, 0));
    }
    snapshot.pinned = rows(&case["pinned"]).into_iter().map(|(x, y, color)| BitmapPinnedPixel { x, y, color }).collect();
    snapshot.restricted = rows(&case["restricted"]).into_iter().map(|(x, y, color)| BitmapRestrictedPixel { x, y, color }).collect();
    snapshot
}

#[test]
fn every_hand_verb_writes_the_listed_mutations_and_undoes_in_one_step() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🖱️hand-selection/🔣️.json")).expect("hand vectors");
    for case in fixture["hand"].as_array().unwrap() {
        let base = document(case);
        let cells: Option<Vec<BitmapPixel>> = case["cells"].as_array().map(|cells| cells.iter().map(|cell| BitmapPixel { x: number(&cell[0]), y: number(&cell[1]) }).collect());
        let addressed = cells.clone().unwrap_or_default();
        let outcome = match case["op"].as_str().unwrap() {
            "pin" => pin(&base, &addressed, number(&case["color"])),
            "restrict" => Ok(restrict(&base, &addressed, &case["colors"].as_array().unwrap().iter().map(number).collect::<Vec<_>>())),
            "release" => Ok(release(&base, &addressed)),
            _ => keep(&base, cells.as_deref(), &case["shown"].as_array().unwrap().iter().map(|color| color.as_u64().map(|color| color as u32)).collect::<Vec<_>>()),
        };
        assert_eq!(outcome.as_ref().err().copied().unwrap_or_default() as u64, case["refused"].as_u64().unwrap_or_default(), "{}", case["id"]);
        let mutations = outcome.unwrap_or_default();
        let kinds: Vec<&str> = mutations.iter().map(|mutation| mutation.semantics().kind).collect();
        assert_eq!(kinds, case["kinds"].as_array().unwrap().iter().map(|kind| kind.as_str().unwrap()).collect::<Vec<_>>(), "{}", case["id"]);
        let mut after = base.clone();
        let mut undo = Vec::new();
        for mutation in &mutations {
            undo.push(mutation.inverse(&after).expect("an applicable mutation has an inverse"));
            after = vcs::apply_mutation(&after, mutation).expect("the mutation applies").0;
        }
        assert_eq!(after.pinned.iter().map(|pin| (pin.x, pin.y, pin.color)).collect::<Vec<_>>(), rows(&case["after"]["pinned"]), "{}", case["id"]);
        assert_eq!(after.restricted.iter().map(|row| (row.x, row.y, row.color)).collect::<Vec<_>>(), rows(&case["after"]["restricted"]), "{}", case["id"]);
        for inverses in undo.into_iter().rev() {
            for mutation in inverses {
                after = vcs::apply_mutation(&after, &mutation).expect("the inverse applies").0;
            }
        }
        assert_eq!(after, base, "{} undoes", case["id"]);
    }
}
