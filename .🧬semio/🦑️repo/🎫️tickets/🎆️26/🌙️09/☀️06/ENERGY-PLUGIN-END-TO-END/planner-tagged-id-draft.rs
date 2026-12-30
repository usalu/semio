//! 🪪️ Detached reference for allocator-local planned identities.
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum PlanId { Existing(u32), Planned(u32) }

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum OpeningId { Window(PlanId), Door(PlanId) }

pub struct PlanIds { next: Option<u32> }
impl PlanIds {
    pub fn new() -> Self { Self { next: Some(0) } }
    pub fn allocate(&mut self) -> Option<PlanId> {
        let value = self.next?;
        self.next = value.checked_add(1);
        Some(PlanId::Planned(value))
    }
}

pub struct Bindings { planned: HashMap<u32, u32>, used: HashSet<u32> }
impl Bindings {
    pub fn new(occupied: impl IntoIterator<Item = u32>) -> Self { Self { planned: HashMap::new(), used: occupied.into_iter().collect() } }
    pub fn bind(&mut self, ordinal: u32, document: u32) -> Result<(), ()> {
        if self.planned.contains_key(&ordinal) || self.used.contains(&document) { return Err(()); }
        self.planned.insert(ordinal, document);
        self.used.insert(document);
        Ok(())
    }
    pub fn resolve(&self, id: PlanId) -> Option<u32> {
        match id { PlanId::Existing(id) => Some(id), PlanId::Planned(ordinal) => self.planned.get(&ordinal).copied() }
    }
    pub fn opening(&self, id: OpeningId) -> Option<OpeningId> {
        match id { OpeningId::Window(id) => Some(OpeningId::Window(PlanId::Existing(self.resolve(id)?))), OpeningId::Door(id) => Some(OpeningId::Door(PlanId::Existing(self.resolve(id)?))) }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SurfaceRefs { pub id: PlanId, pub zone: PlanId, pub like: Option<PlanId>, pub opposite: Option<PlanId> }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OpeningRefs { pub id: OpeningId, pub host: PlanId, pub source: Option<OpeningId> }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResolvedSurface { pub id: u32, pub zone: u32, pub like: Option<u32>, pub opposite: Option<u32> }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResolvedOpeningId { Window(u32), Door(u32) }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResolvedOpening { pub id: ResolvedOpeningId, pub host: u32, pub source: Option<ResolvedOpeningId> }

impl Bindings {
    pub fn surface(&self, face: SurfaceRefs) -> Option<ResolvedSurface> {
        Some(ResolvedSurface { id: self.resolve(face.id)?, zone: self.resolve(face.zone)?, like: match face.like { Some(id) => Some(self.resolve(id)?), None => None }, opposite: match face.opposite { Some(id) => Some(self.resolve(id)?), None => None } })
    }
    pub fn opening_wire(&self, opening: OpeningId) -> Option<ResolvedOpeningId> {
        match opening { OpeningId::Window(id) => Some(ResolvedOpeningId::Window(self.resolve(id)?)), OpeningId::Door(id) => Some(ResolvedOpeningId::Door(self.resolve(id)?)) }
    }
    pub fn opening_refs(&self, opening: OpeningRefs) -> Option<ResolvedOpening> {
        let source = match opening.source { Some(OpeningId::Window(PlanId::Existing(id))) => Some(ResolvedOpeningId::Window(id)), Some(OpeningId::Door(PlanId::Existing(id))) => Some(ResolvedOpeningId::Door(id)), Some(_) => return None, None => None };
        let id = self.opening_wire(opening.id)?;
        if matches!((id, source), (ResolvedOpeningId::Window(_), Some(ResolvedOpeningId::Door(_))) | (ResolvedOpeningId::Door(_), Some(ResolvedOpeningId::Window(_)))) { return None; }
        Some(ResolvedOpening { id, host: self.resolve(opening.host)?, source })
    }
}

pub fn lower_references(bindings: &Bindings, surfaces: &[SurfaceRefs], openings: &[OpeningRefs]) -> Option<(Vec<ResolvedSurface>, Vec<ResolvedOpening>)> {
    let surfaces = surfaces.iter().map(|row| bindings.surface(*row)).collect::<Option<Vec<_>>>()?;
    let openings = openings.iter().map(|row| bindings.opening_refs(*row)).collect::<Option<Vec<_>>>()?;
    Some((surfaces, openings))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_range_and_families_are_distinct() {
        let mut ids = Bindings::new([7, u32::MAX]);
        assert!(ids.bind(1 << 31, 7).is_err());
        ids.bind(1 << 31, 42).unwrap();
        assert_eq!(ids.resolve(PlanId::Existing(1 << 31)), Some(1 << 31));
        assert_eq!(ids.resolve(PlanId::Planned(1 << 31)), Some(42));
        assert_eq!(ids.resolve(PlanId::Existing(u32::MAX)), Some(u32::MAX));
        assert_eq!(ids.resolve(PlanId::Planned(0)), None);
        assert_ne!(OpeningId::Window(PlanId::Existing(7)), OpeningId::Door(PlanId::Existing(7)));
        assert_eq!(ids.opening(OpeningId::Door(PlanId::Planned(1 << 31))), Some(OpeningId::Door(PlanId::Existing(42))));
        let door = OpeningRefs { id: OpeningId::Door(PlanId::Planned(1 << 31)), host: PlanId::Existing(u32::MAX), source: Some(OpeningId::Door(PlanId::Existing(7))) };
        assert_eq!(ids.opening_refs(door).unwrap().host, u32::MAX);
        assert!(ids.opening_refs(OpeningRefs { source: Some(OpeningId::Window(PlanId::Existing(7))), ..door }).is_none());
        assert!(ids.opening_refs(OpeningRefs { host: PlanId::Planned(0), ..door }).is_none());
    }
}
