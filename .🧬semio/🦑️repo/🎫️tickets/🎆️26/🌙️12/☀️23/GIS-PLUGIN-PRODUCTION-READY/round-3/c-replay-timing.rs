use std::collections::HashMap;
use std::time::Instant;
#[derive(Clone, PartialEq, Debug)] pub struct MapFeature { id: String, data: Vec<(String, String)> }
pub struct Insertion { index: usize, row: MapFeature }
pub struct GisMapFeaturesDelta { removed: Vec<()>, inserted: Vec<Insertion>, moved: Vec<()>, modified: Vec<()> }
/// ➕️ Whether `delta` only inserts rows that can go straight into `list`: ascending places within it and ids it does not
/// hold yet. Replaying a large import is one such delta per feature, so nothing but the new row is copied.
fn insertable(delta: &GisMapFeaturesDelta, list: &[MapFeature]) -> bool {
    let mut previous = None;
    delta.removed.is_empty()
        && delta.moved.is_empty()
        && delta.modified.is_empty()
        && delta.inserted.iter().enumerate().all(|(order, insertion)| {
            let placed = previous.is_none_or(|previous| insertion.index > previous) && insertion.index <= list.len() + order;
            previous = Some(insertion.index);
            placed && !list.iter().any(|feature| feature.id == insertion.row.id) && !delta.inserted[..order].iter().any(|earlier| earlier.row.id == insertion.row.id)
        })
}


fn old_commit(base: &Vec<MapFeature>, delta: &GisMapFeaturesDelta) -> Vec<MapFeature> {
    let mut rows: Vec<Option<MapFeature>> = base.clone().into_iter().map(Some).collect();
    let mut slots: Vec<Option<MapFeature>> = (0..rows.len() + delta.inserted.len()).map(|_| None).collect();
    for insertion in &delta.inserted { slots[insertion.index] = Some(insertion.row.clone()); }
    let mut next = 0;
    for slot in slots.iter_mut().filter(|slot| slot.is_none()) { *slot = rows[next].take(); next += 1; }
    let after: Vec<MapFeature> = slots.into_iter().flatten().collect();
    let keys: HashMap<String, usize> = after.iter().enumerate().map(|(i, f)| (f.id.clone(), i)).collect();
    assert_eq!(keys.len(), after.len());
    after
}
fn replay(count: usize, fast: bool) -> (std::time::Duration, Vec<MapFeature>) {
    let mut state: Vec<MapFeature> = Vec::new();
    let start = Instant::now();
    for index in 0..count {
        let row = MapFeature { id: format!("feature-{index}"), data: vec![("id".into(), format!("feature-{index}")), ("lon".into(), "7.4".into()), ("lat".into(), "46.9".into()), ("name".into(), "stop".into())] };
        assert!(!state.iter().any(|feature| feature.id == row.id));
        assert!(!state.iter().any(|feature| feature.id == row.id));
        let delta = GisMapFeaturesDelta { removed: vec![], moved: vec![], modified: vec![], inserted: vec![Insertion { index, row }] };
        let mut post = state.clone();
        if fast { assert!(insertable(&delta, &post)); for insertion in &delta.inserted { post.insert(insertion.index, insertion.row.clone()); } } else { post = old_commit(&post, &delta); }
        state = post;
    }
    (start.elapsed(), state)
}
fn main() {
    for count in [900, 2152, 5000] {
        let (old, expected) = replay(count, false);
        let (new, read) = replay(count, true);
        assert_eq!(read, expected);
        println!("{count} rows: before {old:?}, after {new:?}");
    }
    let row = |id: &str| MapFeature { id: id.into(), data: vec![] };
    let delta = |rows: Vec<(usize, &str)>| GisMapFeaturesDelta { removed: vec![], moved: vec![], modified: vec![], inserted: rows.into_iter().map(|(index, id)| Insertion { index, row: row(id) }).collect() };
    let list = vec![row("a")];
    assert!(insertable(&delta(vec![(0, "b"), (2, "c")]), &list));
    for refused in [vec![(2, "b")], vec![(0, "a")], vec![(1, "b"), (1, "c")], vec![(1, "b"), (2, "b")]] { assert!(!insertable(&delta(refused), &list)); }
}
