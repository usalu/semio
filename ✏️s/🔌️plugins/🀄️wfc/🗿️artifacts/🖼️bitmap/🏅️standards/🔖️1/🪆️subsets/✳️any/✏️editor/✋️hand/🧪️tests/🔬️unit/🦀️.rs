use super::*;
use crate::schema::snapshot::{BitmapPinnedPixel, BitmapRestrictedPixel};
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
            for mutation in inverses.into_iter().rev() {
                after = vcs::apply_mutation(&after, &mutation).expect("the inverse applies").0;
            }
        }
        assert_eq!(after, base, "{} undoes", case["id"]);
    }
}

/// 👥️ A restriction that releases a pin, another user's pin in between, then undo and redo: every pin is where its author left it.
#[test]
fn undoing_a_restriction_that_released_a_pin_keeps_the_pin_another_user_set_in_between() {
    let base = document(&serde_json::json!({ "pinned": [[1, 1, 0]], "restricted": [] }));
    let mut after = base.clone();
    let mut undo = Vec::new();
    let mine = restrict(&base, &[BitmapPixel { x: 1, y: 1 }], &[1, 2]);
    for mutation in &mine {
        undo.push(mutation.inverse(&after).expect("an applicable mutation has an inverse"));
        after = vcs::apply_mutation(&after, mutation).expect("the mutation applies").0;
    }
    for mutation in pin(&after, &[BitmapPixel { x: 2, y: 2 }], 0).expect("an unrestricted pixel takes any colour") {
        after = vcs::apply_mutation(&after, &mutation).expect("the other user's pin applies").0;
    }
    for mutation in undo.into_iter().rev().flat_map(|steps| steps.into_iter().rev()) {
        after = vcs::apply_mutation(&after, &mutation).expect("the inverse applies").0;
    }
    let pins = |snapshot: &BitmapSnapshot| snapshot.pinned.iter().map(|pin| (pin.x, pin.y, pin.color)).collect::<Vec<_>>();
    assert_eq!((pins(&after), after.restricted.is_empty()), (vec![(1, 1, 0), (2, 2, 0)], true), "undo returns the released pin and keeps the other one");
    for mutation in &mine {
        after = vcs::apply_mutation(&after, mutation).expect("redo applies").0;
    }
    assert_eq!(pins(&after), [(2, 2, 0)], "redo releases only the pin the restriction excludes");
}

/// ▶️ Applies an edit as its author's event: each mutation's inverse is read against the state it was applied to.
fn run(snapshot: &mut BitmapSnapshot, mutations: &[BitmapMutation]) -> Vec<BitmapMutation> {
    let mut undo: Vec<Vec<BitmapMutation>> = Vec::new();
    for mutation in mutations {
        undo.push(mutation.inverse(snapshot).expect("an applicable mutation has an inverse"));
        *snapshot = vcs::apply_mutation(snapshot, mutation).expect("the mutation applies").0;
    }
    undo.into_iter().rev().flat_map(|steps| steps.into_iter().rev()).collect()
}

fn cells(rows: &[(u32, u32)]) -> Vec<BitmapPixel> {
    rows.iter().map(|(x, y)| BitmapPixel { x: *x, y: *y }).collect()
}

fn pins(snapshot: &BitmapSnapshot) -> Vec<(u32, u32, u32)> {
    snapshot.pinned.iter().map(|pin| (pin.x, pin.y, pin.color)).collect()
}

/// 👥️ Pins on a selection and another user's pins inside and outside its rectangle: undo and redo move only the selection.
#[test]
fn two_users_pinning_different_pixels_undo_and_redo_only_their_own() {
    let mut document_now = document(&serde_json::json!({ "pinned": [[2, 2, 1]], "restricted": [] }));
    let mine = pin(&document_now, &cells(&[(0, 0), (2, 2), (1, 1)]), 0).expect("unrestricted pixels take any colour");
    assert_eq!(mine.iter().map(|mutation| mutation.semantics().kind).collect::<Vec<_>>(), ["restore-pins"], "one packed edit");
    let undo = run(&mut document_now, &mine);
    let theirs = pin(&document_now, &cells(&[(1, 0), (3, 2)]), 2).expect("unrestricted pixels take any colour");
    run(&mut document_now, &theirs);
    run(&mut document_now, &undo);
    assert_eq!(pins(&document_now), [(1, 0, 2), (2, 2, 1), (3, 2, 2)], "undo restores the selection and keeps the other user's pins");
    run(&mut document_now, &mine);
    assert_eq!(pins(&document_now), [(0, 0, 0), (1, 0, 2), (1, 1, 0), (2, 2, 0), (3, 2, 2)], "redo");
}

/// 👥️ The same for restrictions: another user's restriction inside the selection's rectangle survives undo and redo.
#[test]
fn two_users_restricting_different_pixels_undo_and_redo_only_their_own() {
    let mut document_now = document(&serde_json::json!({ "pinned": [], "restricted": [[0, 0, 2]] }));
    let mine = restrict(&document_now, &cells(&[(0, 0), (2, 1)]), &[0, 1]);
    let undo = run(&mut document_now, &mine);
    let theirs = restrict(&document_now, &cells(&[(1, 0)]), &[2]);
    run(&mut document_now, &theirs);
    let rows = |snapshot: &BitmapSnapshot| snapshot.restricted.iter().map(|row| (row.x, row.y, row.color)).collect::<Vec<_>>();
    run(&mut document_now, &undo);
    assert_eq!(rows(&document_now), [(0, 0, 2), (1, 0, 2)]);
    run(&mut document_now, &mine);
    assert_eq!(rows(&document_now), [(0, 0, 0), (0, 0, 1), (1, 0, 2), (2, 1, 0), (2, 1, 1)]);
}

/// 🧷️ Undoing "keep of a complete solve" restores only the pixels it changed: a pin another user moved on an unchanged one stays.
#[test]
fn undoing_a_complete_keep_leaves_the_pixels_it_did_not_change() {
    let mut document_now = document(&serde_json::json!({ "pinned": [[0, 0, 1]], "restricted": [] }));
    let shown = vec![Some(1); 12];
    let mine = keep(&document_now, None, &shown).expect("nothing is restricted");
    let undo = run(&mut document_now, &mine);
    let theirs = pin(&document_now, &cells(&[(0, 0)]), 2).expect("unrestricted");
    run(&mut document_now, &theirs);
    run(&mut document_now, &undo);
    assert_eq!(pins(&document_now), [(0, 0, 2)]);
}

/// 🐘️ Select all at the largest output: pin, restrict (releasing every pin), release and keep stay one packed pin edit and one
/// packed restriction edit whose encoded forward and inverse operations each fit the 983,040 bytes one edit may take.
#[test]
fn selecting_all_of_the_largest_output_stays_within_one_edit() {
    const LIMIT: usize = 983_040;
    let edge = crate::schema::snapshot::BITMAP_MAX_EDGE;
    let mut document_now = document(&serde_json::json!({ "pinned": [], "restricted": [] }));
    document_now.output.width = edge;
    document_now.output.height = edge;
    let everything: Vec<BitmapPixel> = (0..edge).flat_map(|y| (0..edge).map(move |x| BitmapPixel { x, y })).collect();
    let bytes = |mutations: &[BitmapMutation]| mutations.iter().map(|mutation| protocol::OpBinary::encode_op(mutation).expect("encodes").len()).sum::<usize>();
    let step = |document_now: &mut BitmapSnapshot, name: &str, forward: Vec<BitmapMutation>, count: usize| {
        assert_eq!(forward.len(), count, "{name}");
        assert!(bytes(&forward) < LIMIT, "{name}: {} forward bytes", bytes(&forward));
        let before = document_now.clone();
        let undo = run(document_now, &forward);
        assert!(bytes(&undo) < LIMIT, "{name}: {} inverse bytes", bytes(&undo));
        let mut restored = document_now.clone();
        run(&mut restored, &undo);
        assert!(restored == before, "{name} undoes");
    };
    let forward = pin(&document_now, &everything, 0).expect("unrestricted");
    step(&mut document_now, "pin", forward, 1);
    let forward = restrict(&document_now, &everything, &[1]);
    step(&mut document_now, "restrict", forward, 1);
    assert!(document_now.pinned.is_empty());
    let forward = release(&document_now, &everything);
    step(&mut document_now, "release", forward, 1);
    let forward = keep(&document_now, None, &vec![Some(1); everything.len()]).expect("unrestricted");
    step(&mut document_now, "keep", forward, 1);
}

/// 🥀️ A packed edit replayed after another user shrank the output, removed a colour or excluded one applies what it still can,
/// warns once with the number skipped and never refuses the rest.
#[test]
fn a_packed_edit_skips_stale_pixels_and_applies_the_rest() {
    let base = document(&serde_json::json!({ "pinned": [], "restricted": [] }));
    let everything: Vec<BitmapPixel> = (0..3).flat_map(|y| (0..4).map(move |x| BitmapPixel { x, y })).collect();
    let pins = pin(&base, &everything, 2).expect("unrestricted");
    let sets = restrict(&base, &everything, &[1, 2]);
    let mut shrunk = base.clone();
    shrunk.output.width = 2;
    let mut fewer = base.clone();
    fewer.input.palette.truncate(2);
    let excluded = document(&serde_json::json!({ "pinned": [], "restricted": [[0, 0, 1]] }));
    for (stale, mutation, skipped, pinned, restricted) in [(&shrunk, &pins[0], 6, 6, 0), (&fewer, &pins[0], 12, 0, 0), (&excluded, &pins[0], 1, 11, 1), (&shrunk, &sets[0], 6, 0, 12), (&fewer, &sets[0], 12, 0, 12)] {
        let outcome = vcs::apply_mutation(stale, mutation).expect("a stale pixel never refuses the edit");
        assert_eq!((outcome.0.pinned.len(), outcome.0.restricted.len()), (pinned, restricted));
        let warnings: Vec<_> = outcome.1.iter().filter(|message| message.code.0 == "mutation.partial").collect();
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].message.starts_with(&format!("{skipped} pixel(s)")), "{}", warnings[0].message);
    }
}
