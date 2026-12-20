//! 🧪️ The list plan equals an independent slot oracle and frozen cases on `Vec` and `PagedList` rows, over every small delta.
use super::{RetainedListEdits, RetainedListPlace, RetainedListPlan, RetainedListTake};
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value_persistent::list::PagedList;

#[derive(Clone, Debug, Default)]
pub(crate) struct Edits {
    pub(crate) removed: Vec<usize>,
    pub(crate) moved: Vec<(usize, usize)>,
    pub(crate) inserted: Vec<usize>,
}
impl RetainedListEdits for Edits {
    fn removed_len(&self) -> usize {
        self.removed.len()
    }
    fn removed(&self, i: usize) -> usize {
        self.removed[i]
    }
    fn moved_len(&self) -> usize {
        self.moved.len()
    }
    fn moved(&self, i: usize) -> (usize, usize) {
        self.moved[i]
    }
    fn inserted_len(&self) -> usize {
        self.inserted.len()
    }
    fn inserted(&self, i: usize) -> usize {
        self.inserted[i]
    }
}
type Paged = PagedList<String, { usize::MAX }>;

pub(crate) fn oracle(base: &[String], e: &Edits) -> Option<Vec<String>> {
    let mut taken = vec![false; base.len()];
    for &at in e.removed.iter().chain(e.moved.iter().map(|(from, _)| from)) {
        if at >= base.len() || taken[at] {
            return None;
        }
        taken[at] = true
    }
    let after = base.len() - e.removed.len() + e.inserted.len();
    let mut slots: Vec<Option<String>> = vec![None; after];
    for (i, &at) in e.inserted.iter().enumerate() {
        let slot = slots.get_mut(at)?;
        if slot.is_some() {
            return None;
        }
        *slot = Some(format!("i{i}"))
    }
    for &(from, to) in &e.moved {
        let slot = slots.get_mut(to)?;
        if slot.is_some() {
            return None;
        }
        *slot = Some(base[from].clone())
    }
    let mut survivors = base.iter().zip(&taken).filter(|(_, gone)| !**gone).map(|(row, _)| row.clone());
    for slot in slots.iter_mut().filter(|slot| slot.is_none()) {
        *slot = Some(survivors.next()?)
    }
    Some(slots.into_iter().flatten().collect())
}
fn name(place: RetainedListPlace, carried: &mut [Option<String>]) -> String {
    match place {
        RetainedListPlace::Inserted { inserted } => format!("i{inserted}"),
        RetainedListPlace::Carried { moved } => carried[moved].take().expect("carried row"),
    }
}

fn replay_vec(base: &[String], e: &Edits) -> Vec<String> {
    let plan = RetainedListPlan::new(e, base.len());
    let mut rows = base.to_vec();
    let mut carried = vec![None; e.moved.len()];
    let mut previous = None;
    while let Some((at, take)) = plan.next_take(previous) {
        let row = rows.remove(at);
        if let RetainedListTake::Carry { moved } = take {
            carried[moved] = Some(row)
        }
        previous = Some(at)
    }
    let mut previous = None;
    while let Some((at, place)) = plan.next_place(previous) {
        let row = name(place, &mut carried);
        rows.insert(at, row);
        previous = Some(at)
    }
    rows
}
fn replay_paged(base: &[String], e: &Edits) -> Vec<String> {
    let plan = RetainedListPlan::new(e, base.len());
    let mut rows = Paged::new();
    for row in base {
        rows.push(row.clone())
    }
    let mut carried = vec![None; e.moved.len()];
    let mut previous = None;
    while let Some((at, take)) = plan.next_take(previous) {
        let row = rows.remove(at);
        if let RetainedListTake::Carry { moved } = take {
            carried[moved] = Some(row)
        }
        previous = Some(at)
    }
    let mut previous = None;
    while let Some((at, place)) = plan.next_place(previous) {
        let row = name(place, &mut carried);
        rows.insert(at, row);
        previous = Some(at)
    }
    rows.iter().cloned().collect()
}
fn check(base: &[String], e: &Edits) {
    let plan = RetainedListPlan::new(e, base.len());
    let expected = oracle(base, e);
    assert_eq!(plan.validate().is_ok(), expected.is_some(), "{base:?} {e:?}");
    let Some(expected) = expected else { return };
    assert_eq!(plan.after_len(), expected.len());
    assert_eq!(replay_vec(base, e), expected, "vec {base:?} {e:?}");
    assert_eq!(replay_paged(base, e), expected, "paged {base:?} {e:?}");
    for (at, row) in base.iter().enumerate() {
        match plan.final_index(at) {
            Some(final_at) => assert_eq!(&expected[final_at], row, "final index {at} {e:?}"),
            None => assert!(e.removed.contains(&at)),
        }
    }
}

/// 🔭️ Visits every delta over bases of up to three rows: two removals, two relocations and two insertions at most.
pub(crate) fn each_small_delta(mut visit: impl FnMut(&[String], &Edits)) {
    let pairs: Vec<(usize, usize)> = (0..4).flat_map(|from| (0..4).map(move |to| (from, to))).collect();
    let mut moves: Vec<Vec<(usize, usize)>> = vec![vec![]];
    for a in &pairs {
        moves.push(vec![*a]);
        for b in &pairs {
            moves.push(vec![*a, *b])
        }
    }
    let mut inserts: Vec<Vec<usize>> = vec![vec![]];
    for a in 0..4 {
        inserts.push(vec![a]);
        for b in 0..4 {
            inserts.push(vec![a, b])
        }
    }
    let mut removals: Vec<Vec<usize>> = vec![vec![]];
    for a in 0..4 {
        removals.push(vec![a]);
        for b in 0..4 {
            removals.push(vec![a, b])
        }
    }
    for len in 0..=3usize {
        let base: Vec<String> = (0..len).map(|i| format!("b{i}")).collect();
        for removed in &removals {
            for moved in &moves {
                for inserted in &inserts {
                    visit(&base, &Edits { removed: removed.clone(), moved: moved.clone(), inserted: inserted.clone() })
                }
            }
        }
    }
}

#[test]
fn the_plan_equals_the_independent_slot_oracle_on_vec_and_paged_rows_for_every_small_delta() {
    let mut checked = 0;
    each_small_delta(|base, e| {
        check(base, e);
        checked += 1
    });
    assert!(checked > 100_000);
}

#[test]
fn frozen_cases_equal_the_oracle_the_replay_and_the_recorded_result() {
    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../🗺️list-plan/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in law["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let base: Vec<String> = case["base"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
        let removed: Vec<usize> = case["removed"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect();
        let moved: Vec<(usize, usize)> = case["moved"].as_array().unwrap().iter().map(|v| (v[0].as_u64().unwrap() as usize, v[1].as_u64().unwrap() as usize)).collect();
        let inserted_named: Vec<(usize, String)> = case["inserted"].as_array().unwrap().iter().map(|v| (v[0].as_u64().unwrap() as usize, v[1].as_str().unwrap().to_string())).collect();
        let e = Edits { removed, moved, inserted: inserted_named.iter().map(|(at, _)| *at).collect() };
        let plan = RetainedListPlan::new(&e, base.len());
        match case["expected"].as_array() {
            None => assert!(plan.validate().is_err(), "{id}: must be refused"),
            Some(expected) => {
                plan.validate().unwrap_or_else(|refusal| panic!("{id}: {refusal}"));
                let expected: Vec<String> = expected.iter().map(|v| v.as_str().unwrap().to_string()).collect();
                let mut rows = replay_vec(&base, &e);
                for (i, (_, named)) in inserted_named.iter().enumerate() {
                    for row in &mut rows {
                        if *row == format!("i{i}") {
                            *row = named.clone()
                        }
                    }
                }
                assert_eq!(rows, expected, "{id}");
            }
        }
    }
}

#[test]
fn the_plan_scans_borrowed_coordinates_without_allocating_a_schedule() {
    let e = Edits { removed: vec![0, 2], moved: vec![(1, 3)], inserted: vec![0] };
    let plan = RetainedListPlan::new(&e, 5);
    plan.validate().unwrap();
    assert_eq!(plan.next_take(None), Some((2, RetainedListTake::Remove)));
    assert_eq!(plan.next_take(Some(2)), Some((1, RetainedListTake::Carry { moved: 0 })));
    assert_eq!(plan.next_take(Some(1)), Some((0, RetainedListTake::Remove)));
    assert_eq!(plan.next_take(Some(0)), None);
    assert_eq!(plan.next_place(None), Some((0, RetainedListPlace::Inserted { inserted: 0 })));
    assert_eq!(plan.next_place(Some(0)), Some((3, RetainedListPlace::Carried { moved: 0 })));
    assert_eq!(plan.next_place(Some(3)), None);
    assert_eq!(std::mem::size_of::<RetainedListPlan<'_, Edits>>(), 2 * std::mem::size_of::<usize>());
}
