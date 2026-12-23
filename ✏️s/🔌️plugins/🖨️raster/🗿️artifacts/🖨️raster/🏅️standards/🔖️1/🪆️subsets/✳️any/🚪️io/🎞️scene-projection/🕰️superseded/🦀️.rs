//! 🕰️ The superseded images a paint surface is still fetching. A layer painted faster than its image travels would
//! otherwise never arrive: each transfer would find its image gone. So the image a host is on stays servable, at most one
//! per layer and mask, within the idle encoding budget, while newer ones wait their turn.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

/// 🪟️ Surfaces remembered, the least recently published first to go.
const SURFACES: usize = 32;

/// 🖼️ One image a surface was told about: its content reference and JSON data text.
#[derive(Clone)]
pub(super) struct Offer {
    pub(super) reference: String,
    pub(super) data: Arc<str>,
}

/// 🎰️ One layer's pixels or mask on one surface: the image its last publication named and the superseded one kept, with
/// whether the host has asked for it.
struct Slot {
    current: Offer,
    held: Option<(Offer, bool)>,
}

/// 📚️ The slots of every content-receiving surface, by `(window, surface)`.
#[derive(Default)]
pub(super) struct Superseded {
    surfaces: VecDeque<((String, String), BTreeMap<String, Slot>)>,
}

/// 🙋️ Whether `asked` names a part of `offer`.
fn named(offer: &Offer, asked: &BTreeSet<String>) -> bool {
    offer.reference.split('+').any(|part| asked.contains(part))
}

/// 🔁️ What a slot holds after a publication of `image`, with the content keys the host `asked` of this surface. A held
/// image stays while the host asks for it; one never asked for stays while the host asks for nothing, since its first
/// pages were pushed to it unasked. A newly superseded image is held by the same rule when the slot is free.
fn advance(slot: Option<Slot>, image: Offer, asked: &BTreeSet<String>) -> Slot {
    let Some(mut slot) = slot else { return Slot { current: image, held: None } };
    slot.held = slot.held.take().and_then(|(held, fetched)| if named(&held, asked) { Some((held, true)) } else { (!fetched && asked.is_empty()).then_some((held, false)) });
    if slot.current.reference != image.reference {
        let previous = std::mem::replace(&mut slot.current, image);
        let fetched = named(&previous, asked);
        if slot.held.is_none() && (fetched || asked.is_empty()) {
            slot.held = Some((previous, fetched));
        }
    }
    if slot.held.as_ref().is_some_and(|(held, _)| held.reference == slot.current.reference) {
        slot.held = None;
    }
    slot
}

impl Superseded {
    /// 📮️ Records that `surface` now names the images `current`, by slot, and returns the superseded images it must
    /// still serve. Held images of all surfaces together stay within `budget` bytes, the oldest surface giving up first.
    pub(super) fn publish(&mut self, surface: (String, String), current: BTreeMap<String, Offer>, asked: &BTreeSet<String>, budget: usize) -> Vec<Offer> {
        let mut before = self.surfaces.iter().position(|(held, _)| *held == surface).and_then(|at| self.surfaces.remove(at)).map(|(_, slots)| slots).unwrap_or_default();
        let after = current.into_iter().map(|(name, image)| {
            let slot = advance(before.remove(&name), image, asked);
            (name, slot)
        }).collect();
        self.surfaces.push_back((surface, after));
        while self.surfaces.len() > SURFACES {
            self.surfaces.pop_front();
        }
        while self.held_bytes() > budget {
            let Some(slot) = self.surfaces.iter_mut().flat_map(|(_, slots)| slots.values_mut()).find(|slot| slot.held.is_some()) else { break };
            slot.held = None;
        }
        self.surfaces.back().map_or_else(Vec::new, |(_, slots)| slots.values().filter_map(|slot| slot.held.as_ref().map(|(held, _)| held.clone())).collect())
    }

    /// ⚖️ Bytes of the held images, one image held twice counted once.
    pub(super) fn held_bytes(&self) -> usize {
        self.surfaces.iter().flat_map(|(_, slots)| slots.values()).filter_map(|slot| slot.held.as_ref().map(|(held, _)| (held.reference.as_str(), held.data.len()))).collect::<BTreeMap<_, _>>().into_values().sum()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
