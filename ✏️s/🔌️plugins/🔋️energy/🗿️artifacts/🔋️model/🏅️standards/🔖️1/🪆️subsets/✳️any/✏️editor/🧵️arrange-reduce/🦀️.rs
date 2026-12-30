//! 🧵️ The document side of arranging zones: the planner's difference plus the loads and controls of every copied zone,
//! spelled as one batch of mutations. Ids and names come from the catalogue's allocator.

use super::*;
use crate::editor_interaction::catalogue::{self, Draft};
use crate::snapshot::state::{EnergyModelView, ProjectionFault};
use super::gesture_reduce::building;
use super::model_window::gestures::building::{Boundary, Building, Edit};
use super::model_window::gestures::plan::arrange::{arrange, ArrangeRefusal, Arranged, Arrangement};
use super::model_window::gestures::plan::Targets;
use semio_framework_value::{DslValue, ToValue};
use semio_ui_locale::Locale;
use std::collections::{HashMap, HashSet};

type Output = Emit<EnergyModelMutation, EnergyModelConfigMutation, NoDraftMutation>;

/// 🧳️ The families a copied zone takes with it; schedules and constructions they name are shared.
pub const CARRIED_FAMILIES: [&str; 13] = ["spaces", "people", "lighting", "equipment", "infiltrations", "mechanical_ventilations", "thermostats", "humidistats", "ideal_loads", "zone_equipment", "daylight_zones", "room_air_models", "sizing_objects"];

/// 🗂️ The zone a command names (0: the selection) and its arrangement.
pub(super) fn arrangement_of(command: &EnergyModelEditorCommand) -> Option<(u32, Arrangement)> {
    use EnergyModelEditorCommand as Command;
    Some(match *command {
        Command::CopyZones { zone, dx, dy, dz } => (zone, Arrangement::Copy { offset: [dx, dy, dz] }),
        Command::ArrayZones { zone, count, dx, dy, dz } => (zone, Arrangement::Array { count, offset: [dx, dy, dz] }),
        Command::MirrorZones { zone, x1, y1, x2, y2, in_place } => (zone, Arrangement::Mirror { from: [x1, y1], to: [x2, y2], in_place }),
        Command::RotateZones { zone, degrees, x, y, in_place } => (zone, Arrangement::Rotate { degrees, pivot: x.zip(y).map(|(x, y)| [x, y]), in_place }),
        Command::StackStoreys { zone, count, height } => (zone, Arrangement::Storeys { count, height }),
        _ => return None,
    })
}

/// 🗂️ Whether `command` arranges zones.
pub(super) fn handles(command: &EnergyModelEditorCommand) -> bool { arrangement_of(command).is_some() }

fn refused(reason: ArrangeRefusal) -> Fault {
    refusal(reason.code(), reason.message(Locale::En).to_string(), reason.message(Locale::De).to_string())
}

fn invalid(reason: catalogue::Refusal) -> Fault {
    refusal("app.command.invalid-payload", reason.en, reason.de)
}

fn sources(before: &Building, zone: u32, selection: &[u32]) -> Vec<u32> {
    if zone != 0 { return vec![zone]; }
    let targets = Targets::of(before, selection.iter().copied());
    let host = |face: u32| before.face(face).map(|face| face.zone);
    let windows = targets.windows.iter().filter_map(|id| before.aperture(*id).and_then(|window| host(window.surface)));
    targets.zones.iter().copied().chain(targets.faces.iter().filter_map(|face| host(*face))).chain(windows).collect()
}

struct Stored {
    name: String,
    values: Vec<(String, DslValue)>,
}

fn stored(view: &EnergyModelView<'_>, family: &str, index: usize) -> Option<Stored> {
    let row = catalogue::row(view, family, index)?;
    let name = catalogue::value_of(&row, "name").and_then(DslValue::as_str).unwrap_or("").to_string();
    let values = catalogue::create_leaf(family)?
        .inputs
        .iter()
        .filter(|input| !matches!(input.key.as_str(), "id" | "index" | "name"))
        .filter_map(|input| row.iter().find(|(field, _)| catalogue::camel(field) == input.key).map(|(_, value)| (input.key.clone(), value.clone())))
        .collect();
    Some(Stored { name, values })
}

fn stored_by_id(view: &EnergyModelView<'_>, family: &str, id: u32) -> Result<Stored, Fault> {
    catalogue::ids(view, family)
        .position(|other| other == id)
        .and_then(|index| stored(view, family, index))
        .ok_or_else(|| invalid(catalogue::Refusal::new(format!("'{id}' does not exist in this model."), format!("'{id}' gibt es in diesem Modell nicht."))))
}

fn put(values: &mut Vec<(String, DslValue)>, key: &str, value: DslValue) {
    values.retain(|(other, _)| other != key);
    values.push((key.to_string(), value));
}

fn uint(id: u32) -> DslValue { DslValue::uint(u64::from(id)) }

fn ring_value(ring: &[[f64; 3]]) -> DslValue {
    DslValue::Array(ring.iter().map(|point| DslValue::Array(point.iter().map(|value| DslValue::float(*value)).collect())).collect())
}

fn outside(boundary: Boundary, known: impl Fn(u32) -> EntityId) -> (OutsideBoundary, Option<EntityId>) {
    match boundary {
        Boundary::Outdoor => (OutsideBoundary::OutdoorAir, None),
        Boundary::Ground => (OutsideBoundary::Ground, None),
        Boundary::OtherSide => (OutsideBoundary::OtherSideTemperature, None),
        Boundary::Adiabatic => (OutsideBoundary::Adiabatic, None),
        Boundary::Interzone(other) => (OutsideBoundary::Interzone(known(other)), Some(known(other))),
    }
}

/// 🧾️ The mutations of one arrangement against the unchanged document.
fn spell(view: &EnergyModelView<'_>, before: &Building, arranged: &Arranged) -> Result<Vec<EnergyModelMutation>, Fault> {
    let after = &arranged.building;
    let mut draft = Draft::new(view);
    let mut ids: HashMap<u32, u32> = HashMap::new();
    let mut compound_windows = HashSet::new();
    let mut early_removed = HashSet::new();
    let known = |id: u32, ids: &HashMap<u32, u32>| EntityId(ids.get(&id).copied().unwrap_or(id));
    let origin = |pairs: &[(u32, u32)], id: u32| pairs.iter().find(|(new, _)| *new == id).map_or(id, |(_, source)| *source);
    for edit in super::gesture_reduce::ordered_edits(before, after) {
        match edit {
            Edit::CreateZone(zone) => {
                let source = stored_by_id(view, "zones", origin(&arranged.zones, zone.id))?;
                let id = draft.add("zones", &source.name, "", &source.values).map_err(invalid)?;
                ids.insert(zone.id, id);
            }
            Edit::CreateFace(face) => {
                let mut source = stored_by_id(view, "surfaces", face.like.unwrap_or(face.id))?;
                put(&mut source.values, "zoneId", uint(known(face.zone, &ids).0));
                put(&mut source.values, "class", face.class.to_value());
                put(&mut source.values, "verticesM", ring_value(&face.ring));
                put(&mut source.values, "boundary", outside(face.boundary, |id| known(id, &ids)).0.kind().to_value());
                put(&mut source.values, "interzoneSurfaceId", DslValue::Null);
                put(&mut source.values, "sunExposed", DslValue::Bool(face.sun));
                put(&mut source.values, "windExposed", DslValue::Bool(face.wind));
                let id = draft.add("surfaces", &source.name, "", &source.values).map_err(invalid)?;
                ids.insert(face.id, id);
            }
            Edit::CreateWindow(window) => {
                let mut source = stored_by_id(view, "fenestrations", origin(&arranged.windows, window.id))?;
                put(&mut source.values, "surfaceId", uint(known(window.surface, &ids).0));
                let id = draft.add("fenestrations", &source.name, "", &source.values).map_err(invalid)?;
                if window.authored { draft.steps.push(crate::fenestration_geometry_mutations::replace_fenestration_vertices(EntityId(id), window.ring)); }
            }
            Edit::Vertices { face, ring } => {
                for window in before.apertures.iter().filter(|window| window.surface == face && after.aperture(window.id).is_none()) {
                    if early_removed.insert(window.id) { draft.steps.push(crate::fenestration_mutations::delete_fenestration(EntityId(window.id))); }
                }
                let apertures = super::gesture_reduce::compound_apertures(before, after, face);
                compound_windows.extend(apertures.iter().map(|window| window.id.0));
                draft.steps.push(crate::surface_mutations::ReplaceSurfaceWithApertures { id: known(face, &ids), new_vertices_m: ring, apertures: apertures.into_iter().collect() }.into());
            },
            Edit::Window { id, ring, .. } => { if !compound_windows.contains(&id) { draft.steps.push(crate::fenestration_geometry_mutations::replace_fenestration_vertices(EntityId(id), ring)); } },
            Edit::RemoveWindow(window) => { if !early_removed.contains(&window) { draft.steps.push(crate::fenestration_mutations::delete_fenestration(EntityId(window))); } },
            Edit::Rehost { window, surface } => draft.steps.push(crate::fenestration_mutations::change_fenestration_surface(EntityId(window), known(surface, &ids))),
            Edit::Disconnect(a, b) => draft.steps.push(crate::boundary_mutations::disconnect_surfaces(known(a, &ids), known(b, &ids))),
            Edit::Connect(a, b) => draft.steps.push(crate::boundary_mutations::connect_surfaces(known(a, &ids), known(b, &ids), None)),
            Edit::Boundary { face, boundary } => {
                let (kind, partner) = outside(boundary, |id| known(id, &ids));
                draft.steps.push(crate::boundary_mutations::change_surface_boundary_condition(known(face, &ids), kind.kind(), partner));
            }
            Edit::Class { face, class } => draft.steps.push(crate::surface_properties_mutations::change_surface_class(known(face, &ids), class)),
            Edit::Exposure { face, sun, wind } => {
                let id = known(face, &ids);
                if let Some(old) = before.face(face) {
                    if old.sun != sun { draft.steps.push(crate::boundary_mutations::change_surface_sun_exposed(id, sun)); }
                    if old.wind != wind { draft.steps.push(crate::boundary_mutations::change_surface_wind_exposed(id, wind)); }
                }
            }
            Edit::Volume { zone, volume } => draft.steps.push(crate::zone_mutations::change_zone_volume(EntityId(zone), volume)),
        }
    }
    for (provisional, source) in &arranged.zones {
        let zone = known(*provisional, &ids).0;
        for family in CARRIED_FAMILIES {
            for index in 0..catalogue::count(view, family) {
                let owned = catalogue::row(view, family, index).is_some_and(|row| catalogue::value_of(&row, "zone_id").and_then(DslValue::as_u64) == Some(u64::from(*source)));
                if !owned { continue; }
                let Some(mut row) = stored(view, family, index) else { continue };
                put(&mut row.values, "zoneId", uint(zone));
                draft.add(family, &row.name, "", &row.values).map_err(invalid)?;
            }
        }
    }
    Ok(draft.steps)
}

/// 🧮️ One arrangement of the live document: its mutations and what to tell the person who asked.
pub(super) fn arrange_steps(view: &EnergyModelView<'_>, zone: u32, arrangement: &Arrangement, selection: &[u32], locale: Locale) -> Result<(Vec<EnergyModelMutation>, String), Fault> {
    let latch = ProjectionFault::default();
    let rows = view.rows(&latch);
    let before = building(view, &rows);
    let arranged = arrange(&before, arrangement, &sources(&before, zone, selection)).map_err(refused)?;
    let steps = spell(view, &before, &arranged)?;
    latch.finish().map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("energy.model.projection"), error.to_string()))?;
    let message = match locale {
        Locale::En => format!("{} zones added, {} surface pairs matched, {} adjacencies could not be paired.", arranged.zones.len(), arranged.paired, arranged.skipped),
        Locale::De => format!("{} Zonen hinzugefügt, {} Flächenpaare verbunden, {} Berührungen konnten nicht gepaart werden.", arranged.zones.len(), arranged.paired, arranged.skipped),
    };
    Ok((steps, message))
}

/// 🕹️ Runs one arrange command as a single publication, so one undo step.
pub(super) fn arrange_emit(command: &EnergyModelEditorCommand, doc: &ArtifactView<'_, EnergyModelSnapshot>, selection: &[String], view: Option<&semio_plugin::ViewModel>) -> Result<Output, Fault> {
    let locale = view.map_or(Locale::En, |view| view.locale);
    let selection: Vec<u32> = selection.iter().filter_map(|id| id.parse().ok()).collect();
    let run = || -> Result<Output, Fault> {
        let (zone, arrangement) = arrangement_of(command).ok_or_else(|| refusal("app.command.invalid-payload", "not an arrange command", "kein Anordnungsbefehl"))?;
        let (artifact_mutations, message) = arrange_steps(&doc.snapshot.model.read(), zone, &arrangement, &selection, locale)?;
        let mut emit = Output { artifact_mutations, ..Default::default() };
        emit.effects.push(semio_plugin::kernel::Effect::Notify { message });
        Ok(emit)
    };
    run().map_err(|fault| localized(fault, view.map(|view| view.locale)))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
