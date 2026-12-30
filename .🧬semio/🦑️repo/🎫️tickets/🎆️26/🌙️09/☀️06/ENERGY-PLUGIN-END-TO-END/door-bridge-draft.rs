//! 🚪️ Typed, fallible editor spelling for window and door changes.
use super::*;
use super::model_window::gestures::doors::{ApertureKind, OpeningKey};
use crate::surface_mutations::{CompoundApertureVertices, CompoundOpeningKind};

/// 🔎️ Finds the unique family-specific opening and rejects duplicate rows.
pub(crate) fn opening(building: &Building, key: OpeningKey) -> Result<Option<&Aperture>, Fault> {
    let mut rows = building.apertures.iter().filter(|row| OpeningKey::of(row) == key);
    let value = rows.next();
    if rows.next().is_some() { return Err(invalid("The opening identity is not unique.", "Die Identität der Öffnung ist nicht eindeutig.")); }
    Ok(value)
}

/// 🪟️ Collects all same-host changed rings and scalar fields for one compound event.
pub(crate) fn compound(before: &Building, after: &Building, host: u32) -> Result<Vec<CompoundApertureVertices>, Fault> {
    let mut changes = Vec::new();
    for next in after.apertures.iter().filter(|row| row.surface == host) {
        let key = OpeningKey::of(next);
        opening(after, key)?;
        let Some(old) = opening(before, key)? else { continue };
        if old.surface != host { continue; }
        let old_ring: &[[f64; 3]] = if old.authored { &old.ring } else { &[] };
        let new_ring: &[[f64; 3]] = if next.authored { &next.ring } else { &[] };
        let area = (old.area != next.area).then_some(next.area);
        let height = (old.height != next.height).then_some(next.height);
        let sill = (old.sill != next.sill).then_some(next.sill);
        if old_ring != new_ring || area.is_some() || height.is_some() || sill.is_some() {
            changes.push(CompoundApertureVertices { kind: key.compound_kind(), id: EntityId(key.id()), new_vertices_m: new_ring.to_vec(), new_area_m2: area, new_height_m: height, new_sill_height_m: sill });
        }
    }
    Ok(changes)
}

/// 📦️ Prepares one semantic event and the exact opening keys it covers.
pub(crate) fn host_event(before: &Building, after: &Building, host: u32) -> Result<Option<(EnergyModelMutation, HashSet<OpeningKey>)>, Fault> {
    if host == 0 || host >= NEW_ID { return Err(invalid("The host identity is invalid.", "Die Identität der Wand ist ungültig.")); }
    let old = before.face(host).ok_or_else(|| invalid("The original wall does not exist.", "Die ursprüngliche Wand existiert nicht."))?;
    let next = after.face(host).ok_or_else(|| invalid("The candidate wall does not exist.", "Die neue Wand existiert nicht."))?;
    let apertures = compound(before, after, host)?;
    if old.ring == next.ring && apertures.is_empty() { return Ok(None); }
    let keys = apertures.iter().map(|row| match row.kind { CompoundOpeningKind::Window => OpeningKey::Window(row.id.0), CompoundOpeningKind::Door => OpeningKey::Door(row.id.0) }).collect();
    let mutation = crate::surface_mutations::ReplaceSurfaceWithApertures { id: EntityId(host), new_vertices_m: next.ring.clone(), apertures: apertures.into_iter().collect() };
    Ok(Some((mutation.into(), keys)))
}

/// 🚦️ Retires removed openings before a host event and tracks every included identity.
pub(crate) fn flush_host(before: &Building, after: &Building, host: u32, removed: &mut HashSet<OpeningKey>, included: &mut HashSet<OpeningKey>, steps: &mut Vec<EnergyModelMutation>) -> Result<(), Fault> {
    for previous in before.apertures.iter().filter(|row| row.surface == host) {
        let key = OpeningKey::of(previous);
        if opening(after, key)?.is_none() && removed.insert(key) { steps.push(delete(key)?); }
    }
    if let Some((event, keys)) = host_event(before, after, host)? { included.extend(keys); steps.push(event); }
    Ok(())
}

/// 🧮️ Resolves only a mapped provisional identity; a missing mapping aborts the whole batch.
pub(crate) fn resolve(id: u32, ids: &HashMap<u32, EntityId>) -> Result<EntityId, Fault> {
    if id < NEW_ID { Ok(EntityId(id)) } else { ids.get(&id).copied().filter(|id| id.0 < NEW_ID).ok_or_else(|| invalid("A new entity has no document identity.", "Eine neue Entität hat keine Dokumentidentität.")) }
}

/// 🧱️ A wall proved to exist already or to have a created-wall mapping in this batch.
#[derive(Clone, Copy)]
pub(crate) struct ResolvedHost { id: EntityId, planned: u32 }
impl ResolvedHost { pub(crate) fn id(self) -> EntityId { self.id } }

/// 🔗️ Resolves only actual candidate faces, with provisional faces mapped by their create operation.
pub(crate) fn resolve_host(host: u32, after: &Building, created_faces: &HashMap<u32, EntityId>, rows: &crate::snapshot::state::EnergyRowsView<'_>) -> Result<ResolvedHost, Fault> {
    let fail = || invalid("The door host has no created wall.", "Für die Wand der Tür wurde keine Wand erstellt.");
    let mut faces = after.faces.iter().filter(|face| face.id == host);
    faces.next().ok_or_else(&fail)?;
    if faces.next().is_some() { return Err(fail()); }
    let id = if host >= NEW_ID { created_faces.get(&host).copied().ok_or_else(&fail)? } else { EntityId(host) };
    if id.0 >= NEW_ID || (host < NEW_ID && rows.surfaces.iter().filter(|row| row.id == id).count() != 1) { return Err(fail()); }
    Ok(ResolvedHost { id, planned: host })
}

/// 🆕️ Allocates a document identity once, refusing duplicates and the provisional range.
pub(crate) fn allocate(provisional: u32, next: &mut u32, ids: &mut HashMap<u32, EntityId>, view: &EnergyModelView<'_>, rows: &crate::snapshot::state::EnergyRowsView<'_>) -> Result<EntityId, Fault> {
    if provisional < NEW_ID || ids.contains_key(&provisional) || *next == 0 || *next >= NEW_ID || ids.values().any(|id| id.0 == *next) || rows.doors.iter().any(|row| row.id.0 == *next) || catalogue::families().iter().filter(|family| family.id_space == "entity").any(|family| catalogue::ids(view, &family.family).any(|id| id == *next)) { return Err(invalid("No unique document identity is available.", "Keine eindeutige Dokumentidentität ist verfügbar.")); }
    let id = EntityId(*next);
    *next = next.checked_add(1).ok_or_else(|| invalid("No unique document identity is available.", "Keine eindeutige Dokumentidentität ist verfügbar."))?;
    ids.insert(provisional, id);
    Ok(id)
}

pub(crate) fn valid_assembly(id: EntityId, opaque_only: bool, rows: &crate::snapshot::state::EnergyRowsView<'_>) -> bool {
    let mut found = rows.constructions.iter().filter(|construction| construction.id == id);
    let Some(construction) = found.next() else { return false };
    if found.next().is_some() || construction.layer_material_ids.is_empty() { return false; }
    let layers = &construction.layer_material_ids;
    let glazing = layers.iter().any(|id| rows.glazing_materials.iter().any(|row| row.id == *id) || rows.gas_materials.iter().any(|row| row.id == *id));
    if glazing {
        !opaque_only && layers.len() % 2 == 1 && layers.len() < 2 * crate::model::MAX_PANES && layers.iter().enumerate().all(|(index, id)| {
            if index % 2 == 0 { rows.glazing_materials.iter().filter(|row| row.id == *id).count() == 1 }
            else { rows.gas_materials.iter().filter(|row| row.id == *id).count() == 1 }
        })
    } else { layers.iter().all(|id| rows.materials.iter().filter(|row| row.id == *id).count() == 1) }
}

/// 🧱️ Uses exactly the existing host's opaque, nonempty material assembly.
pub(crate) fn opaque_host_assembly(host: EntityId, rows: &crate::snapshot::state::EnergyRowsView<'_>) -> Result<EntityId, Fault> {
    let fail = || invalid("The wall needs an existing opaque construction for this door.", "Die Wand benötigt eine vorhandene opake Konstruktion für diese Tür.");
    let mut surfaces = rows.surfaces.iter().filter(|surface| surface.id == host);
    let surface = surfaces.next().ok_or_else(&fail)?;
    if surfaces.next().is_some() || !valid_assembly(surface.construction_id, true, rows) { return Err(fail()); }
    Ok(surface.construction_id)
}

/// 🚪️ Adds a door using the original host assembly; it never creates materials or constructions.
pub(crate) fn create_door(opening: &Aperture, host: ResolvedHost, provisional: u32, next: &mut u32, ids: &mut HashMap<u32, EntityId>, view: &EnergyModelView<'_>, rows: &crate::snapshot::state::EnergyRowsView<'_>) -> Result<EnergyModelMutation, Fault> {
    if opening.kind != ApertureKind::Door || opening.surface != host.planned || opening.id != provisional { return Err(invalid("The door host is invalid.", "Die Wand der Tür ist ungültig.")); }
    let assembly = opaque_host_assembly(host.id, rows)?;
    let id = allocate(provisional, next, ids, view, rows)?;
    let ring = if opening.authored { opening.ring.clone() } else { Vec::new() };
    Ok(crate::door_mutations::create_door(id, opening.name.clone(), host.id, assembly, opening.area, opening.height, opening.sill, ring, None))
}

/// 🧬️ Copies a door with its original assembly and a separately resolved new host.
pub(crate) fn copy_door(opening: &Aperture, source: EntityId, host: ResolvedHost, next: &mut u32, ids: &mut HashMap<u32, EntityId>, view: &EnergyModelView<'_>, rows: &crate::snapshot::state::EnergyRowsView<'_>) -> Result<EnergyModelMutation, Fault> {
    if opening.kind != ApertureKind::Door || opening.surface != host.planned || source.0 >= NEW_ID { return Err(invalid("The copied door or host is invalid.", "Die kopierte Tür oder ihre Wand ist ungültig.")); }
    let mut originals = rows.doors.iter().filter(|door| door.id == source);
    let original = originals.next().ok_or_else(|| invalid("The copied door does not exist.", "Die kopierte Tür existiert nicht."))?;
    if originals.next().is_some() || !valid_assembly(original.construction_id, false, rows) { return Err(invalid("The copied door has no unique construction.", "Die kopierte Tür hat keine eindeutige Konstruktion.")); }
    let id = allocate(opening.id, next, ids, view, rows)?;
    let ring = if opening.authored { opening.ring.clone() } else { Vec::new() };
    Ok(crate::door_mutations::create_door(id, opening.name.clone(), host.id, original.construction_id, opening.area, opening.height, opening.sill, ring, None))
}

/// 🗑️ Removes exactly the selected opening family.
pub(crate) fn delete(key: OpeningKey) -> Result<EnergyModelMutation, Fault> {
    if key.id() >= NEW_ID { return Err(invalid("The opening identity is invalid.", "Die Identität der Öffnung ist ungültig.")); }
    Ok(match key { OpeningKey::Window(id) => crate::fenestration_mutations::delete_fenestration(EntityId(id)), OpeningKey::Door(id) => crate::door_mutations::delete_door(EntityId(id)) })
}

/// 🧲️ Rehosts exactly the selected opening family.
pub(crate) fn rehost(key: OpeningKey, host: ResolvedHost) -> Result<EnergyModelMutation, Fault> {
    if key.id() >= NEW_ID { return Err(invalid("The opening host is invalid.", "Die Wand der Öffnung ist ungültig.")); }
    Ok(match key { OpeningKey::Window(id) => crate::fenestration_mutations::change_fenestration_surface(EntityId(id), host.id), OpeningKey::Door(id) => crate::door_mutations::change_door_surface(EntityId(id), host.id) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(kind: ApertureKind, authored: bool) -> Aperture {
        Aperture { kind, id: 7, surface: 10, name: String::new(), ring: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 2.0], [0.0, 0.0, 2.0]], area: 2.0, height: 2.0, sill: 0.0, authored }
    }

    #[test]
    fn same_id_in_two_families_stays_distinct_and_scalar_only_change_is_compound() {
        let before = Building { apertures: vec![row(ApertureKind::Window, true), row(ApertureKind::Door, false)], ..Default::default() };
        let mut after = before.clone();
        after.apertures[1].area = 2.4;
        let changes = compound(&before, &after, 10).unwrap();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].kind, CompoundOpeningKind::Door);
        assert_eq!(changes[0].id, EntityId(7));
        assert!(changes[0].new_vertices_m.is_empty());
        assert_eq!(changes[0].new_area_m2, Some(2.4));
        assert_eq!(changes[0].new_height_m, None);
        assert_eq!(opening(&before, OpeningKey::Window(7)).unwrap().unwrap().kind, ApertureKind::Window);
        assert_eq!(opening(&before, OpeningKey::Door(7)).unwrap().unwrap().kind, ApertureKind::Door);
        after.apertures.push(after.apertures[1].clone());
        assert!(compound(&before, &after, 10).is_err());
    }

    #[test]
    fn unresolved_and_provisional_identifiers_never_escape() {
        let mut ids = HashMap::new();
        assert!(resolve(NEW_ID, &ids).is_err());
        ids.insert(NEW_ID, EntityId(42));
        assert_eq!(resolve(NEW_ID, &ids).unwrap(), EntityId(42));
        assert_eq!(OpeningKey::parse("window:7"), Some(OpeningKey::Window(7)));
        assert_eq!(OpeningKey::parse("door:7"), Some(OpeningKey::Door(7)));
        assert!(OpeningKey::parse("7").is_none());
    }
}
