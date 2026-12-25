//! 🫗️ Backings under touching fills, so that anti-aliasing never lets the background shine through their common borders.

use std::collections::{BTreeSet, HashMap};

/// 🟦️ One opaque fill: its target layer and its loops, each outline followed by its holes. Fills come in the order
/// their backings are painted: by target layer, larger area first.
pub struct SeamFill {
    pub target: usize,
    pub loops: Vec<Vec<[f64; 2]>>,
}

type Key = [u64; 2];

struct Region {
    fill: usize,
    loops: std::ops::Range<usize>,
}

fn key(point: [f64; 2]) -> Key {
    point.map(|value| (value + 0.0).to_bits())
}

fn is_hole(points: &[[f64; 2]]) -> bool {
    (0..points.len()).map(|index| points[index][0] * points[(index + 1) % points.len()][1] - points[(index + 1) % points.len()][0] * points[index][1]).sum::<f64>() < 0.0
}

fn edges(points: &[[f64; 2]]) -> impl Iterator<Item = ([f64; 2], [f64; 2])> + '_ {
    (0..points.len()).map(|index| (points[index], points[(index + 1) % points.len()]))
}

/// 🛏️ The common borders of all fills, indexed once; every backing is then built on its own.
pub struct Seams<'a> {
    fills: &'a [SeamFill],
    loops: Vec<&'a [[f64; 2]]>,
    regions: Vec<Region>,
    owners: HashMap<(Key, Key), usize>,
    own: Vec<std::ops::Range<usize>>,
}

impl<'a> Seams<'a> {
    pub fn new(fills: &'a [SeamFill]) -> Self {
        let mut loops = Vec::new();
        let mut regions: Vec<Region> = Vec::new();
        let mut own = Vec::with_capacity(fills.len());
        for (fill, source) in fills.iter().enumerate() {
            let first = regions.len();
            for points in &source.loops {
                match regions.last_mut() {
                    Some(region) if region.fill == fill && is_hole(points) => region.loops.end += 1,
                    _ => regions.push(Region { fill, loops: loops.len()..loops.len() + 1 }),
                }
                loops.push(points.as_slice());
            }
            own.push(first..regions.len());
        }
        let mut owners = HashMap::new();
        for (index, region) in regions.iter().enumerate() {
            for points in &loops[region.loops.clone()] {
                owners.extend(edges(points).map(|(from, to)| ((key(from), key(to)), index)));
            }
        }
        Self { fills, loops, regions, owners, own }
    }

    /// 🫗️ The loops to paint in the colour of fill `fill`, before every fill: its regions united with the touching
    /// regions of later fills (of other target layers only `across_targets`), or `None` when nothing later touches it.
    pub fn backing(&self, fill: usize, across_targets: bool) -> Option<Vec<Vec<[f64; 2]>>> {
        let mut later = BTreeSet::new();
        for region in &self.regions[self.own[fill].clone()] {
            for points in &self.loops[region.loops.clone()] {
                for (from, to) in edges(points) {
                    let Some(&other) = self.owners.get(&(key(to), key(from))) else { continue };
                    let next = self.regions[other].fill;
                    if next > fill && (across_targets || self.fills[next].target == self.fills[fill].target) {
                        later.insert(other);
                    }
                }
            }
        }
        (!later.is_empty()).then(|| self.union(self.own[fill].clone().chain(later)))
    }

    /// 🪡️ The boundary of a union of regions that only touch: common borders run both ways and cancel.
    fn union(&self, regions: impl Iterator<Item = usize>) -> Vec<Vec<[f64; 2]>> {
        let mut order = Vec::new();
        let mut alive: HashMap<(Key, Key), usize> = HashMap::new();
        for region in regions {
            for points in &self.loops[self.regions[region].loops.clone()] {
                for (from, to) in edges(points) {
                    if alive.remove(&(key(to), key(from))).is_none() {
                        alive.insert((key(from), key(to)), order.len());
                        order.push((from, to));
                    }
                }
            }
        }
        let kept: Vec<_> = order.iter().enumerate().filter(|&(index, &(from, to))| alive.get(&(key(from), key(to))) == Some(&index)).map(|(_, &edge)| edge).collect();
        let mut leaving: HashMap<Key, Vec<[f64; 2]>> = HashMap::new();
        for &(from, to) in &kept {
            leaving.entry(key(from)).or_default().push(to);
        }
        let mut loops = Vec::new();
        for &(from, _) in &kept {
            let mut next = |at: [f64; 2]| leaving.get_mut(&key(at)).and_then(Vec::pop);
            let Some(mut at) = next(from) else { continue };
            let mut ring = vec![from];
            while key(at) != key(from) {
                ring.push(at);
                let Some(following) = next(at) else { break };
                at = following;
            }
            let corners: Vec<_> = (0..ring.len())
                .filter(|&index| {
                    let [before, point, after] = [ring[(index + ring.len() - 1) % ring.len()], ring[index], ring[(index + 1) % ring.len()]];
                    (point[0] - before[0]) * (after[1] - point[1]) != (point[1] - before[1]) * (after[0] - point[0])
                })
                .map(|index| ring[index])
                .collect();
            if corners.len() > 2 {
                loops.push(corners);
            }
        }
        loops
    }
}

#[cfg(test)]
#[path = "../🧪️tests/🫗️backing/🦀️.rs"]
mod tests;
