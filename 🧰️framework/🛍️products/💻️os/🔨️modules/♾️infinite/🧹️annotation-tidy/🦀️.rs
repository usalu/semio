//! 🧹️ What a tidied layout means for comments and frames: a frame keeps its room around its nodes, a comment stays by its
//! nearest node, nothing ends up on top of anything else. The React canvas twin is `🕸️NodeGraph/🗒️annotations/🧹️tidy/🟦️.ts`;
//! the flow guest and the native canvas both call this.

use std::collections::{BTreeMap, BTreeSet, HashMap};

const GAP: f64 = 24.0;

/// ▭️ A rectangle by its top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TidyRect {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl TidyRect {
    fn holds(&self, x: f64, y: f64) -> bool {
        x >= self.left && x <= self.left + self.width && y >= self.top && y <= self.top + self.height
    }
    fn overlaps(&self, other: &TidyRect) -> bool {
        self.left < other.left + other.width && other.left < self.left + self.width && self.top < other.top + other.height && other.top < self.top + self.height
    }
    fn union(self, other: TidyRect) -> TidyRect {
        let (left, top) = (self.left.min(other.left), self.top.min(other.top));
        TidyRect { left, top, width: (self.left + self.width).max(other.left + other.width) - left, height: (self.top + self.height).max(other.top + other.height) - top }
    }
}

/// 🔵️ A graph node by its centre and size.
#[derive(Clone, Debug)]
pub struct TidyNode {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// 🗒️ A comment or a frame as it was before the tidy.
#[derive(Clone, Debug)]
pub struct TidyAnnotation {
    pub id: String,
    pub frame: bool,
    pub rect: TidyRect,
}

struct Group {
    nodes: Vec<usize>,
    frames: Vec<usize>,
    notes: Vec<usize>,
    id: String,
}

fn root(group: &mut [usize], index: usize) -> usize {
    let mut at = index;
    while group[at] != at {
        group[at] = group[group[at]];
        at = group[at];
    }
    at
}

/// 🧭️ The centre of every node and the rectangle of every annotation once `moves` (new node centres) are applied, or
/// nothing when there is no annotation or no move.
pub fn tidy_annotations(nodes: &[TidyNode], annotations: &[TidyAnnotation], moves: &HashMap<String, (f64, f64)>) -> Option<(Vec<(f64, f64)>, Vec<(String, TidyRect)>)> {
    if annotations.is_empty() || moves.is_empty() {
        return None;
    }
    let mut at: Vec<(f64, f64)> = nodes.iter().map(|node| moves.get(&node.id).copied().unwrap_or((node.x, node.y))).collect();
    let frames: Vec<&TidyAnnotation> = annotations.iter().filter(|annotation| annotation.frame).collect();
    let members: Vec<Vec<usize>> = frames.iter().map(|frame| (0..nodes.len()).filter(|&index| frame.rect.holds(nodes[index].x, nodes[index].y)).collect()).collect();
    let encloses = |outer: &TidyRect, inner: &TidyRect| inner.width * inner.height < outer.width * outer.height && outer.holds(inner.left, inner.top) && outer.holds(inner.left + inner.width, inner.top + inner.height);
    let nested: Vec<Vec<usize>> = frames.iter().map(|outer| (0..frames.len()).filter(|&index| encloses(&outer.rect, &frames[index].rect)).collect()).collect();
    let holding: Vec<Vec<usize>> = (0..frames.len()).map(|index| std::iter::once(index).chain(nested[index].iter().copied()).flat_map(|frame| members[frame].iter().copied()).collect::<BTreeSet<_>>().into_iter().collect()).collect();
    let mut group: Vec<usize> = (0..frames.len()).collect();
    let mut owner: HashMap<usize, usize> = HashMap::new();
    for index in 0..frames.len() {
        for &inner in &nested[index] {
            let (from, to) = (root(&mut group, inner), root(&mut group, index));
            group[from] = to;
        }
        for &node in &holding[index] {
            match owner.get(&node).copied() {
                None => {
                    owner.insert(node, index);
                }
                Some(first) => {
                    let (from, to) = (root(&mut group, index), root(&mut group, first));
                    group[from] = to;
                }
            }
        }
    }

    let span = |points: &mut dyn Iterator<Item = (f64, f64)>| points.fold((f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY), |all, (x, y)| (all.0.min(x), all.1.min(y), all.2.max(x), all.3.max(y)));
    let mut sized: BTreeMap<usize, TidyRect> = BTreeMap::new();
    for (index, frame) in frames.iter().enumerate() {
        if holding[index].is_empty() {
            continue;
        }
        let before = span(&mut holding[index].iter().map(|&node| (nodes[node].x, nodes[node].y)));
        let after = span(&mut holding[index].iter().map(|&node| at[node]));
        let (left, top) = (frame.rect.left + after.0 - before.0, frame.rect.top + after.1 - before.1);
        let width = (frame.rect.left + frame.rect.width + after.2 - before.2 - left).max(40.0);
        let height = (frame.rect.top + frame.rect.height + after.3 - before.3 - top).max(40.0);
        sized.insert(index, TidyRect { left, top, width, height });
    }

    let notes: Vec<&TidyAnnotation> = annotations.iter().filter(|annotation| !annotation.frame).chain(frames.iter().enumerate().filter(|(index, _)| !sized.contains_key(index)).map(|(_, frame)| *frame)).collect();
    let anchors: Vec<(Option<usize>, Option<usize>)> = notes
        .iter()
        .map(|note| {
            let (x, y) = (note.rect.left + note.rect.width / 2.0, note.rect.top + note.rect.height / 2.0);
            let area = |index: usize| frames[index].rect.width * frames[index].rect.height;
            let holder = sized.keys().copied().filter(|&index| frames[index].rect.holds(x, y)).min_by(|&a, &b| area(a).total_cmp(&area(b)));
            let reachable: Vec<usize> = holder.map_or_else(|| (0..nodes.len()).collect(), |index| holding[index].clone());
            let distance = |index: usize| (nodes[index].x - x).powi(2) + (nodes[index].y - y).powi(2);
            (reachable.into_iter().min_by(|&a, &b| distance(a).total_cmp(&distance(b))), holder)
        })
        .collect();
    let placed = |note: usize, at: &[(f64, f64)]| {
        let (dx, dy) = anchors[note].0.map_or((0.0, 0.0), |anchor| (at[anchor].0 - nodes[anchor].x, at[anchor].1 - nodes[anchor].y));
        TidyRect { left: notes[note].rect.left + dx, top: notes[note].rect.top + dy, ..notes[note].rect }
    };
    let node_rect = |index: usize, at: &[(f64, f64)]| TidyRect { left: at[index].0 - nodes[index].width / 2.0, top: at[index].1 - nodes[index].height / 2.0, width: nodes[index].width, height: nodes[index].height };

    let mut groups: BTreeMap<(bool, usize), Group> = BTreeMap::new();
    for &index in sized.keys() {
        let key = (false, root(&mut group, index));
        groups.entry(key).or_insert_with(|| Group { nodes: Vec::new(), frames: Vec::new(), notes: Vec::new(), id: frames[index].id.clone() }).frames.push(index);
    }
    for (index, node) in nodes.iter().enumerate() {
        match owner.get(&index).copied() {
            Some(held) => {
                if let Some(entry) = groups.get_mut(&(false, root(&mut group, held))) {
                    entry.nodes.push(index);
                }
            }
            None => {
                groups.insert((true, index), Group { nodes: vec![index], frames: Vec::new(), notes: Vec::new(), id: node.id.clone() });
            }
        }
    }
    for (note, (_, holder)) in anchors.iter().enumerate() {
        if let Some(held) = holder {
            if let Some(entry) = groups.get_mut(&(false, root(&mut group, *held))) {
                entry.notes.push(note);
            }
        }
    }

    let mut shifted = vec![0.0; notes.len()];
    let mut order: Vec<(TidyRect, Group)> = groups
        .into_values()
        .filter_map(|entry| {
            let rects = entry.nodes.iter().map(|&index| node_rect(index, &at)).chain(entry.frames.iter().map(|index| sized[index])).chain(entry.notes.iter().map(|&note| placed(note, &at)));
            let bounds = rects.reduce(TidyRect::union)?;
            Some((bounds, entry))
        })
        .collect();
    order.sort_by(|a, b| a.0.top.total_cmp(&b.0.top).then(a.0.left.total_cmp(&b.0.left)).then_with(|| a.1.id.cmp(&b.1.id)));
    let mut settled: Vec<(TidyRect, bool)> = Vec::with_capacity(order.len());
    for (bounds, entry) in order {
        let framed = !entry.frames.is_empty();
        let mut down = 0.0;
        while let Some(blocker) = settled.iter().find(|other| (framed || other.1) && other.0.overlaps(&TidyRect { top: bounds.top + down, ..bounds })) {
            down = blocker.0.top + blocker.0.height + GAP - bounds.top;
        }
        for &node in &entry.nodes {
            at[node].1 += down;
        }
        for index in &entry.frames {
            if let Some(rect) = sized.get_mut(index) {
                rect.top += down;
            }
        }
        for &note in &entry.notes {
            if anchors[note].0.is_none() {
                shifted[note] = down;
            }
        }
        settled.push((TidyRect { top: bounds.top + down, ..bounds }, framed));
    }

    let mut blockers: Vec<TidyRect> = (0..nodes.len()).map(|index| node_rect(index, &at)).chain(settled.iter().filter(|other| other.1).map(|other| other.0)).collect();
    let mut result: Vec<(String, TidyRect)> = sized.iter().map(|(&index, &rect)| (frames[index].id.clone(), rect)).collect();
    for (index, note) in notes.iter().enumerate() {
        let (anchor, holder) = anchors[index];
        let mut rect = placed(index, &at);
        rect.top += shifted[index];
        if anchor.is_some() {
            let reach = if holder.is_none() { blockers.len() } else { nodes.len() };
            while let Some(blocker) = blockers[..reach].iter().find(|other| other.overlaps(&rect)) {
                rect.top = blocker.top - rect.height - GAP;
            }
        }
        result.push((note.id.clone(), rect));
        blockers.push(rect);
    }
    Some((at, result))
}
