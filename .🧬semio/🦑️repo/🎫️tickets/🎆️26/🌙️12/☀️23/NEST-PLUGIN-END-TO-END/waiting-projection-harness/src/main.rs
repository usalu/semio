use std::collections::BTreeSet;
mod semio_s_plugin_nest_engine { pub mod planar { pub mod compiled { pub const MAX_INSTANCES: usize = 100_000; } } }
#[derive(Debug, PartialEq, Eq, Clone)] struct Nest2dInstanceKey { part_id: String, copy: u32 }
struct Part { id: String, quantity: u32 }
struct Placement { part_id: String, copy: u32 }
struct Rules { linear: Option<()> }
struct Nest2dSnapshot { parts: Vec<Part>, placements: Vec<Placement>, rules: Rules }
struct WaitingProjection<'a> {
    parts: Vec<(&'a str, u32, usize, Vec<u32>)>,
    total: usize,
}

impl<'a> WaitingProjection<'a> {
    fn new(document: &'a Nest2dSnapshot) -> Self {
        let mut placed = std::collections::BTreeMap::<&str, Vec<u32>>::new();
        for row in &document.placements {
            placed.entry(&row.part_id).or_default().push(row.copy);
        }
        for copies in placed.values_mut() {
            copies.sort_unstable();
            copies.dedup();
        }
        let mut total = 0usize;
        let parts = document.parts.iter().map(|part| {
            let copies = placed.get(part.id.as_str()).map(|copies| {
                let end = copies.partition_point(|copy| *copy < part.quantity);
                copies[..end].to_vec()
            }).unwrap_or_default();
            total = total.saturating_add(part.quantity as usize - copies.len());
            (part.id.as_str(), part.quantity, total, copies)
        }).collect();
        let limit = if document.rules.linear.is_some() { 0 } else { semio_s_plugin_nest_engine::planar::compiled::MAX_INSTANCES };
        Self { parts, total: total.min(limit) }
    }

    fn len(&self) -> usize { self.total }

    fn get(&self, index: usize) -> Option<Nest2dInstanceKey> {
        if index >= self.total { return None; }
        let at = self.parts.partition_point(|part| part.2 <= index);
        let (id, quantity, _, copies) = &self.parts[at];
        let start = if at == 0 { 0 } else { self.parts[at - 1].2 };
        let target = index - start;
        let (mut low, mut high) = (0u64, u64::from(*quantity));
        while low < high {
            let mid = (low + high) / 2;
            let excluded = copies.partition_point(|copy| u64::from(*copy) <= mid);
            if mid as usize + 1 - excluded > target { high = mid; } else { low = mid + 1; }
        }
        Some(Nest2dInstanceKey { part_id: (*id).into(), copy: low as u32 })
    }
}


fn main() {
 let doc = Nest2dSnapshot { parts: vec![Part{id: "a".into(),quantity:100_000},Part{id: "b".into(),quantity:23}], placements: vec![Placement{part_id:"a".into(),copy:0},Placement{part_id:"a".into(),copy:99990},Placement{part_id:"a".into(),copy:99990},Placement{part_id:"b".into(),copy:12},Placement{part_id:"b".into(),copy:100}], rules: Rules{linear:None} };
 let placed: BTreeSet<_> = doc.placements.iter().map(|p| (p.part_id.as_str(), p.copy)).collect();
 let expected: Vec<_> = doc.parts.iter().flat_map(|p| (0..p.quantity).map(move |copy| (p.id.as_str(),copy))).filter(|v| !placed.contains(v)).take(100_000).map(|(id,copy)| Nest2dInstanceKey{part_id:id.into(),copy}).collect();
 let projection=WaitingProjection::new(&doc); assert_eq!(projection.len(),expected.len());
 for index in (0..64).chain(99_900..100_000) { assert_eq!(projection.get(index), expected.get(index).cloned()); }
 assert_eq!(projection.get(100_000), None);
 println!("verified {} copies, including late page and duplicate/out-of-range placements",projection.len());
}
