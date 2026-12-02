//! 🌿️ Source-compatible draft for sparse child origin lookup in XML diff composition.

struct SparseMid<'a> { base_len: usize, removed: &'a [usize], added: &'a [(usize, usize)] }

impl SparseMid<'_> {
    fn origin(&self, index: usize) -> Option<ChildOrigin> {
        let len = self.base_len.checked_sub(self.removed.len())?.checked_add(self.added.len())?;
        if index >= len { return None; }
        match self.added.binary_search_by_key(&index, |entry| entry.0) {
            Ok(position) => Some(ChildOrigin::Added(self.added[position].1)),
            Err(before) => {
                let rank = index - before;
                let mut low = 0;
                let mut high = self.removed.len();
                while low < high {
                    let middle = low + (high - low) / 2;
                    if self.removed[middle] - middle <= rank { low = middle + 1; } else { high = middle; }
                }
                Some(ChildOrigin::Base(rank + low))
            },
        }
    }
}

fn absorb_children_rows(d1: XmlChildrenDiff, d2: &XmlChildrenDiff) -> XmlChildrenDiff {
    let mut sorted_removed = d1.removed.clone();
    sorted_removed.sort_unstable();
    sorted_removed.dedup();
    let mut sorted_added: Vec<_> = d1.added.iter().enumerate().map(|(ordinal, added)| (added.index, ordinal)).collect();
    sorted_added.sort_unstable();
    let d1_ref_max = d1.removed.iter().copied().chain(d1.modified.iter().map(|m| m.index)).max();
    let required = d1.added.iter().map(|a| a.index).chain(d2.removed.iter().copied()).chain(d2.modified.iter().map(|m| m.index)).max();
    let referenced = d1_ref_max.map_or(0, |index| index.checked_add(1).expect("index exceeds representable child length"));
    let needed = required.map_or(0, |index| index.checked_add(1).expect("index exceeds representable child length"));
    let synthetic_base = if needed > sorted_added.len() {
        (needed - sorted_added.len()).checked_add(d1.removed.len()).expect("child length overflow").max(referenced)
    } else {
        referenced
    };
    if sorted_added.windows(2).any(|entries| entries[0].0 == entries[1].0) {
        let surviving = synthetic_base - sorted_removed.len();
        let mut final_added = Vec::with_capacity(sorted_added.len());
        for (index, ordinal) in sorted_added {
            let at = index.min(surviving + final_added.len());
            let before = final_added.partition_point(|entry: &(usize, usize)| entry.0 < at);
            for (position, _) in &mut final_added[before..] { *position += 1; }
            final_added.insert(before, (at, ordinal));
        }
        sorted_added = final_added;
    }
    let mid = SparseMid { base_len: synthetic_base, removed: &sorted_removed, added: &sorted_added };

    let mut removed = d1.removed.clone();
    let mut modified = d1.modified.clone();
    let mut working_added = d1.added;
    let mut annihilated: std::collections::HashSet<usize> = std::collections::HashSet::new();

    for &r2 in &d2.removed {
        match mid.origin(r2).as_ref() {
            Some(ChildOrigin::Base(bi)) => {
                if !removed.contains(bi) {
                    removed.push(*bi);
                }
                modified.retain(|m| &m.index != bi);
            }
            Some(ChildOrigin::Added(k)) => {
                annihilated.insert(*k);
            }
            None => {}
        }
    }
    for m2 in &d2.modified {
        match mid.origin(m2.index).as_ref() {
            Some(ChildOrigin::Base(bi)) => {
                if removed.contains(bi) {
                    continue;
                }
                match modified.iter_mut().find(|m| &m.index == bi) {
                    Some(existing) => existing.diff = absorb_node_rows(existing.diff.clone(), m2.diff.clone()),
                    None => modified.push(XmlChildModified { index: *bi, diff: m2.diff.clone() }),
                }
            }
            Some(ChildOrigin::Added(k)) => {
                if annihilated.contains(k) {
                    continue;
                }
                if let Some(add) = working_added.get_mut(*k) {
                    add.item = apply_node_diff(&add.item, &m2.diff);
                }
            }
            None => {}
        }
    }

    let mut added = Vec::new();
    for (k, add) in working_added.into_iter().enumerate() {
        if annihilated.contains(&k) {
            continue;
        }
        let final_index = transform_index(add.index, &d2.removed, &d2.added);
        added.push(XmlChildAdded { index: final_index, item: add.item });
    }
    for a2 in &d2.added {
        added.push(a2.clone());
    }
    added.sort_by_key(|a| a.index);

    XmlChildrenDiff { removed, modified, added }
}
