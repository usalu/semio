//! 🧵️ The document side of direct editing: runs the 3D window's gesture session or a typed planner over the live model
//! and spells the edits of a finished plan as mutations, one batch per gesture, so one undo step.

use super::*;
use crate::editor_interaction::catalogue;
use crate::snapshot::state::{EnergyModelView, ProjectionFault};
use super::model_window::gestures::building::{upright, Aperture, Boundary, Building, Edit, Face, Refusal, NEW_ID};
use super::model_window::gestures::plan::{self, Targets};
use super::model_window::gestures::session::{self, Phase, Pointer, Tool};
use super::model_window::transient::EnergyModelWindowTransient as State;
use semio_ui_locale::Locale;
use std::collections::{HashMap, HashSet};

type Output = Emit<EnergyModelMutation, EnergyModelConfigMutation, NoDraftMutation>;

/// 🗂️ Whether `command` is one of the direct-editing commands.
pub(super) fn handles(command: &EnergyModelEditorCommand) -> bool {
    use EnergyModelEditorCommand as Command;
    matches!(
        command,
        Command::WorldPointerDown { .. }
            | Command::WorldPointerMove { .. }
            | Command::WorldPointerUp { .. }
            | Command::GesturePoint { .. }
            | Command::GestureCommit
            | Command::GestureCancel
            | Command::SetDrawHeight { .. }
            | Command::SetResultPeriod { .. }
            | Command::DrawZone { .. }
            | Command::AddWindow { .. }
            | Command::SetWindowRatio { .. }
            | Command::MoveSelection { .. }
            | Command::MoveCorner { .. }
            | Command::MatchZones
    )
}

fn invalid(en: &str, de: &str) -> Fault {
    refusal("app.command.invalid-payload", en, de)
}

fn refused(refused: Refusal) -> Fault {
    refusal(refused.code(), refused.message(Locale::En).to_string(), refused.message(Locale::De).to_string())
}

/// 🏗️ The building of the live document, with the boundaries, exposures, volumes and adjacencies the scene does not read.
pub(super) fn building(view: &EnergyModelView<'_>, rows: &crate::snapshot::state::EnergyRowsView<'_>) -> Building {
    let mut building = Building::of(view);
    for (zone, row) in building.zones.iter_mut().zip(rows.zones.iter()) {
        zone.volume = row.volume_m3;
    }
    for (face, row) in building.faces.iter_mut().zip(rows.surfaces.iter()) {
        face.boundary = match row.outside_boundary_condition {
            OutsideBoundary::OutdoorAir => Boundary::Outdoor,
            OutsideBoundary::Ground => Boundary::Ground,
            OutsideBoundary::OtherSideTemperature => Boundary::OtherSide,
            OutsideBoundary::Adiabatic => Boundary::Adiabatic,
            OutsideBoundary::Interzone(partner) => Boundary::Interzone(partner.0),
        };
        (face.sun, face.wind) = (row.sun_exposed, row.wind_exposed);
    }
    building.pairs = view.adjacency_pairs.iter().map(|pair| (pair.surface_a_id.0, pair.surface_b_id.0)).collect();
    building
}

/// 🧱️ Gives new faces a construction: that of the face they were split from, else of a face of the same class, else the
/// first opaque one, else a newly created default.
struct Constructions {
    chosen: Vec<(u32, SurfaceClass, EntityId)>,
    fallback: Option<EntityId>,
}

/// 🪟️ Selects authored aperture ring changes that remain on the same edited host.
pub(super) fn compound_apertures(before: &Building, after: &Building, face: u32) -> Vec<crate::surface_mutations::CompoundApertureVertices> {
    let mut apertures = Vec::new();
    for window in after.apertures.iter().filter(|window| window.surface == face) {
        let Some(old) = before.aperture(window.id) else { continue };
        if old.surface != face || !window.authored { continue; }
        let edited = old.ring != window.ring || old.area != window.area || old.height != window.height || old.sill != window.sill;
        if edited && (old.ring != window.ring || !old.authored) { apertures.push(crate::surface_mutations::CompoundApertureVertices { id: EntityId(window.id), new_vertices_m: window.ring.clone() }); }
    }
    apertures
}

/// 🧩️ Finds unchanged authored apertures moved onto a co-planar child of an edited host.
pub(super) fn coincident_split_rehosts(before: &Building, after: &Building, face: u32) -> Vec<(u32, u32)> {
    let (Some(old_host), Some(new_host)) = (before.face(face), after.face(face)) else { return Vec::new() };
    before.apertures.iter().filter(|window| window.surface == face && window.authored && window.ring.len() >= 3).filter_map(|window| {
        let next = after.aperture(window.id)?;
        if next.surface < NEW_ID || next.ring != window.ring || !next.authored { return None; }
        let child = after.face(next.surface)?;
        if child.like != Some(face) { return None; }
        let frame = super::model_window::gestures::geometry::Frame::of(&child.ring)?;
        let same_plane = old_host.ring.iter().chain(&new_host.ring).chain(&window.ring).all(|point| {
            let distance = frame.height(*point);
            distance.is_finite() && distance.abs() <= crate::model::FENESTRATION_PLANE_TOLERANCE_M
        });
        same_plane.then_some((window.id, next.surface))
    }).collect()
}

/// 🧾️ Moves eligible split rehosts between child creation and the original host reduction.
pub(super) fn ordered_edits(before: &Building, after: &Building) -> Vec<Edit> {
    let mut created = HashSet::new();
    let mut rehosted = HashSet::new();
    let mut ordered = Vec::new();
    for edit in after.edits(before) {
        if let Edit::CreateFace(face) = &edit { created.insert(face.id); }
        if let Edit::Vertices { face, .. } = &edit {
            for (window, child) in coincident_split_rehosts(before, after, *face) {
                if created.contains(&child) && rehosted.insert(window) { ordered.push(Edit::Rehost { window, surface: child }); }
            }
        }
        if let Edit::Rehost { window, .. } = &edit { if rehosted.contains(window) { continue; } }
        ordered.push(edit);
    }
    ordered
}

impl Constructions {
    fn of(rows: &crate::snapshot::state::EnergyRowsView<'_>) -> Self {
        let chosen = rows.surfaces.iter().map(|surface| (surface.id.0, surface.class, surface.construction_id)).collect();
        let materials: std::collections::BTreeSet<u32> = rows.materials.iter().map(|material| material.id.0).collect();
        let fallback = rows.constructions.iter().find(|construction| !construction.layer_material_ids.is_empty() && construction.layer_material_ids.iter().all(|id| materials.contains(&id.0))).map(|construction| construction.id);
        Self { chosen, fallback }
    }
    fn pick(&mut self, face: &Face, rows: &crate::snapshot::state::EnergyRowsView<'_>, next: &mut u32, locale: Locale, steps: &mut Vec<EnergyModelMutation>) -> EntityId {
        let inherited = face.like.and_then(|like| self.chosen.iter().find(|(id, _, _)| *id == like));
        if let Some(found) = inherited.or_else(|| self.chosen.iter().find(|(_, class, _)| *class == face.class)) {
            return found.2;
        }
        if let Some(fallback) = self.fallback {
            return fallback;
        }
        let (material, construction) = (EntityId(*next), EntityId(*next + 1));
        *next += 2;
        let [material_name, construction_name] = match locale { Locale::En => ["Default concrete", "Default construction"], Locale::De => ["Standardbeton", "Standardkonstruktion"] };
        steps.push(crate::material_mutations::create_material(rows.materials.len() as u32, material, material_name.to_string(), crate::model::SurfaceRoughness::MediumRough, 0.2, 0.51, 1400.0, 1000.0, 0.9, 0.7, 0.7));
        steps.push(crate::construction_mutations::create_construction(rows.constructions.len() as u32, construction, construction_name.to_string(), vec![material]));
        self.fallback = Some(construction);
        construction
    }
}

/// 🧾️ The mutations of the edits between `before` and `after`, with document ids for provisional ones.
fn mutations(before: &Building, after: &Building, view: &EnergyModelView<'_>, rows: &crate::snapshot::state::EnergyRowsView<'_>, locale: Locale) -> Vec<EnergyModelMutation> {
    let mut next = catalogue::next_entity_id(view);
    let mut ids: HashMap<u32, EntityId> = HashMap::new();
    let mut constructions = Constructions::of(rows);
    let glazed = rows.fenestrations.get(0);
    let mut steps: Vec<EnergyModelMutation> = Vec::new();
    let mut compound_windows = HashSet::new();
    let mut early_removed = HashSet::new();
    let mint = |provisional: u32, next: &mut u32, ids: &mut HashMap<u32, EntityId>| {
        let id = EntityId(*next);
        *next += 1;
        ids.insert(provisional, id);
        id
    };
    let known = |id: u32, ids: &HashMap<u32, EntityId>| if id >= NEW_ID { ids.get(&id).copied().unwrap_or(EntityId(id)) } else { EntityId(id) };
    let polygon = |window: u32, ring: Vec<[f64; 3]>| -> EnergyModelMutation { crate::fenestration_geometry_mutations::replace_fenestration_vertices(EntityId(window), ring) };
    for edit in ordered_edits(before, after) {
        match edit {
            Edit::CreateZone(zone) => {
                let id = mint(zone.id, &mut next, &mut ids);
                steps.push(crate::zone_mutations::create_zone(id, zone.name, zone.volume, 1, true, true, None));
            }
            Edit::CreateFace(face) => {
                let construction = constructions.pick(&face, rows, &mut next, locale, &mut steps);
                let zone = known(face.zone, &ids);
                let id = mint(face.id, &mut next, &mut ids);
                let kind = match face.boundary { Boundary::Ground => OutsideBoundary::Ground, Boundary::OtherSide => OutsideBoundary::OtherSideTemperature, Boundary::Adiabatic => OutsideBoundary::Adiabatic, Boundary::Outdoor | Boundary::Interzone(_) => OutsideBoundary::OutdoorAir };
                steps.push(crate::surface_mutations::create_surface(id, face.name, zone, face.class, face.ring, construction, kind.kind(), None, face.sun, face.wind, 1, None));
            }
            Edit::Vertices { face, ring } => {
                for window in before.apertures.iter().filter(|window| window.surface == face && after.aperture(window.id).is_none()) {
                    if early_removed.insert(window.id) { steps.push(crate::fenestration_mutations::delete_fenestration(EntityId(window.id))); }
                }
                let apertures = compound_apertures(before, after, face);
                compound_windows.extend(apertures.iter().map(|window| window.id.0));
                steps.push(crate::surface_mutations::ReplaceSurfaceWithApertures { id: known(face, &ids), new_vertices_m: ring, apertures: apertures.into_iter().collect() }.into());
            },
            Edit::RemoveWindow(window) => { if !early_removed.contains(&window) { steps.push(crate::fenestration_mutations::delete_fenestration(EntityId(window))); } },
            Edit::Rehost { window, surface } => steps.push(crate::fenestration_mutations::change_fenestration_surface(EntityId(window), known(surface, &ids))),
            Edit::Window { id, ring, area, height, sill } => {
                if let Some(old) = before.aperture(id) {
                    if (old.area - area).abs() > 1e-9 { steps.push(crate::fenestration_geometry_mutations::change_fenestration_area(EntityId(id), area)); }
                    if (old.height - height).abs() > 1e-9 { steps.push(crate::fenestration_geometry_mutations::change_fenestration_height(EntityId(id), height)); }
                    if (old.sill - sill).abs() > 1e-9 { steps.push(crate::fenestration_geometry_mutations::change_fenestration_sill_height(EntityId(id), sill)); }
                    if (old.ring != ring || !old.authored) && !compound_windows.contains(&id) { steps.push(polygon(id, ring)); }
                }
            }
            Edit::CreateWindow(Aperture { id: provisional, surface, name, ring, area, height, sill, .. }) => {
                let host = known(surface, &ids);
                let id = mint(provisional, &mut next, &mut ids);
                let (u_value, shgc, vlt, frame, divider, glazing) = glazed.as_ref().map_or((2.7, 0.7, 0.78, 0.0, 0.0, None), |window| (window.u_value_w_m2k, window.shgc, window.vlt, window.frame_conductance_w_k, window.divider_conductance_w_k, window.glazing_construction_id));
                steps.push(crate::fenestration_mutations::create_fenestration(id, name, host, u_value, shgc, vlt, area, height, sill, frame, divider, 0.0, 0.0, 0.0, 0.0, glazing, None));
                steps.push(polygon(id.0, ring));
            }
            Edit::Disconnect(a, b) => steps.push(crate::boundary_mutations::disconnect_surfaces(known(a, &ids), known(b, &ids))),
            Edit::Connect(a, b) => steps.push(crate::boundary_mutations::connect_surfaces(known(a, &ids), known(b, &ids), None)),
            Edit::Boundary { face, boundary } => {
                let (kind, partner) = match boundary { Boundary::Outdoor => (OutsideBoundary::OutdoorAir, None), Boundary::Ground => (OutsideBoundary::Ground, None), Boundary::OtherSide => (OutsideBoundary::OtherSideTemperature, None), Boundary::Adiabatic => (OutsideBoundary::Adiabatic, None), Boundary::Interzone(other) => { let other = known(other, &ids); (OutsideBoundary::Interzone(other), Some(other)) } };
                steps.push(crate::boundary_mutations::change_surface_boundary_condition(known(face, &ids), kind.kind(), partner));
            }
            Edit::Class { face, class } => steps.push(crate::surface_properties_mutations::change_surface_class(known(face, &ids), class)),
            Edit::Exposure { face, sun, wind } => {
                let id = known(face, &ids);
                if let Some(old) = before.face(face) {
                    if old.sun != sun { steps.push(crate::boundary_mutations::change_surface_sun_exposed(id, sun)); }
                    if old.wind != wind { steps.push(crate::boundary_mutations::change_surface_wind_exposed(id, wind)); }
                }
            }
            Edit::Volume { zone, volume } => steps.push(crate::zone_mutations::change_zone_volume(EntityId(zone), volume)),
        }
    }
    steps
}

fn footprint(text: &str, x: f64, y: f64, width: f64, depth: f64) -> Result<Vec<[f64; 2]>, Fault> {
    if text.trim().is_empty() {
        return Ok(vec![[x, y], [x + width, y], [x + width, y + depth], [x, y + depth]]);
    }
    text.split(|c: char| c.is_whitespace() || c == ';')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (a, b) = pair.split_once(',').ok_or_else(|| invalid("write footprint points as x,y x,y x,y", "Grundrisspunkte als x,y x,y x,y schreiben"))?;
            match (a.trim().parse::<f64>(), b.trim().parse::<f64>()) {
                (Ok(a), Ok(b)) => Ok([a, b]),
                _ => Err(invalid("a footprint point is not a number pair", "ein Grundrisspunkt ist kein Zahlenpaar")),
            }
        })
        .collect()
}

/// 🧱️ The upright walls a typed window action addresses: the named surface, else the selected walls, the walls of
/// selected zones or the hosts of selected windows.
fn walls(building: &Building, surface: u32, selection: &[u32]) -> Vec<u32> {
    if surface != 0 { return vec![surface]; }
    let targets = Targets::of(building, selection.iter().copied());
    let mut walls: Vec<u32> = targets.faces.iter().copied().filter(|id| building.face(*id).is_some_and(|face| upright(&face.ring))).collect();
    walls.extend(targets.windows.iter().filter_map(|id| building.aperture(*id).map(|window| window.surface)));
    walls.extend(building.faces.iter().filter(|face| targets.zones.contains(&face.zone) && face.class == SurfaceClass::ExteriorWall && upright(&face.ring)).map(|face| face.id));
    walls.sort_unstable();
    walls.dedup();
    walls
}

fn typed(command: &EnergyModelEditorCommand, before: &Building, selection: &[u32], view: Option<&semio_plugin::ViewModel>) -> Result<(Building, Option<String>), Fault> {
    use EnergyModelEditorCommand as Command;
    let locale = view.map_or(Locale::En, |view| view.locale);
    let refuse = |reason| refused(reason);
    let after = match command {
        Command::DrawZone { footprint: text, x, y, width, depth, height, base, name } => plan::draw_zone(before, &footprint(text, *x, *y, *width, *depth)?, *base, *height, Some(name.as_str()), locale).map_err(refuse)?,
        Command::AddWindow { surface, width, height, sill, offset } => {
            let wall = *walls(before, *surface, selection).first().ok_or_else(|| refuse(Refusal::NoWall))?;
            plan::window_at(before, wall, *width, *height, *sill, *offset, locale).map_err(refuse)?
        }
        Command::SetWindowRatio { surface, ratio, sill } => plan::window_ratio(before, &walls(before, *surface, selection), *ratio, *sill, locale).map_err(refuse)?,
        Command::MoveSelection { element, dx, dy, dz } => {
            let targets = if *element == 0 { Targets::of(before, selection.iter().copied()) } else { Targets::of(before, [*element]) };
            plan::move_by(before, &targets, [*dx, *dy, *dz]).map_err(refuse)?
        }
        Command::MoveCorner { element, corner, dx, dy, dz } => {
            let element = if *element != 0 { *element } else { selection.iter().copied().find(|id| before.face(*id).is_some() || before.aperture(*id).is_some()).ok_or_else(|| refuse(Refusal::NothingSelected))? };
            plan::move_corner(before, element, *corner as usize, [*dx, *dy, *dz]).map_err(refuse)?
        }
        Command::MatchZones => {
            let matched = plan::match_zones(before);
            let message = match locale {
                Locale::En => format!("{} surface pairs matched, {} adjacencies could not be paired.", matched.paired, matched.skipped),
                Locale::De => format!("{} Flächenpaare verbunden, {} Berührungen konnten nicht gepaart werden.", matched.paired, matched.skipped),
            };
            return Ok((matched.building, Some(message)));
        }
        _ => return Err(invalid("not a typed direct edit", "keine getippte Direktbearbeitung")),
    };
    Ok((after, None))
}

fn quiet(engagements: bool) -> UiDirtyScope {
    UiDirtyScope::Partial { window_bodies: vec![model_window::WINDOW_KIND_ID.to_string()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements, measures: false, labels: false }
}

/// 🕹️ Runs one direct-editing command: the publication of the document and, for a window gesture, the window's next
/// transient state.
pub(super) fn gesture_emit(
    command: &EnergyModelEditorCommand,
    doc: &ArtifactView<'_, EnergyModelSnapshot>,
    selection: &[String],
    hidden: &[u32],
    view: Option<&semio_plugin::ViewModel>,
    transient: &State,
) -> Result<(Output, Option<State>), Fault> {
    gesture_step(command, doc, selection, hidden, view, transient).map_err(|fault| localized(fault, view.map(|view| view.locale)))
}

fn gesture_step(
    command: &EnergyModelEditorCommand,
    doc: &ArtifactView<'_, EnergyModelSnapshot>,
    selection: &[String],
    hidden: &[u32],
    view: Option<&semio_plugin::ViewModel>,
    transient: &State,
) -> Result<(Output, Option<State>), Fault> {
    use EnergyModelEditorCommand as Command;
    let selection: Vec<u32> = selection.iter().filter_map(|id| id.parse().ok()).collect();
    let latch = ProjectionFault::default();
    let model = doc.snapshot.model.read();
    let rows = model.rows(&latch);
    let selection = if matches!(command, Command::WorldPointerDown { .. } | Command::WorldPointerMove { .. } | Command::WorldPointerUp { .. }) { model_window::visibility::Visible::new(&model, hidden).selection(&selection) } else { selection };
    let mut before = building(&model, &rows);
    before.concealed = hidden.to_vec();
    let locale = view.map_or(Locale::En, |view| view.locale);
    let tool = Tool::of(view.and_then(|view| view.window_utility(None)));
    let step = match command {
        Command::WorldPointerDown { x, y, z, units_per_pixel, free } => Some(session::advance(transient, &before, tool, &selection, Phase::Down, Pointer { at: [*x, *y, *z], units_per_pixel: *units_per_pixel, free: *free }, locale)),
        Command::WorldPointerMove { x, y, z, units_per_pixel, free } => Some(session::advance(transient, &before, tool, &selection, Phase::Move, Pointer { at: [*x, *y, *z], units_per_pixel: *units_per_pixel, free: *free }, locale)),
        Command::WorldPointerUp { x, y, z, units_per_pixel, free } => Some(session::advance(transient, &before, tool, &selection, Phase::Up, Pointer { at: [*x, *y, *z], units_per_pixel: *units_per_pixel, free: *free }, locale)),
        Command::GesturePoint { x, y, relative } => Some(session::typed_point(transient, &before, *x, *y, *relative)),
        Command::GestureCommit => Some(session::commit(transient, &before, locale)),
        Command::GestureCancel => Some(session::Step { state: session::idle(transient, tool), commit: None }),
        Command::SetResultPeriod { period } => Some(session::Step { state: session::State { period: *period, ..transient.clone() }, commit: None }),
        Command::SetDrawHeight { height, base } => {
            if !(0.1..=1000.0).contains(height) || base.is_some_and(|base| !base.is_finite()) { return Err(refused(Refusal::BadHeight)); }
            let mut state = transient.clone();
            (state.height, state.base) = (*height, base.unwrap_or(state.base));
            Some(session::Step { state, commit: None })
        }
        _ => None,
    };
    let (after, state, message) = match step {
        Some(step) => (step.commit, Some(step.state), None),
        None => {
            let (after, message) = typed(command, &before, &selection, view)?;
            (Some(after), None, message)
        }
    };
    let artifact_mutations = after.map_or_else(Vec::new, |after| mutations(&before, &after, &model, &rows, locale));
    latch.finish().map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("energy.model.projection"), error.to_string()))?;
    let mut emit = Output { artifact_mutations, ..Default::default() };
    if emit.artifact_mutations.is_empty() && state.is_some() { emit.ui_scope = quiet(!matches!(command, Command::WorldPointerMove { .. })); }
    emit.effects.extend(message.map(|message| semio_plugin::kernel::Effect::Notify { message }));
    Ok((emit, state))
}

#[cfg(test)]
mod compound_tests {
    use super::*;

    fn aperture(id: u32, authored: bool) -> Aperture { Aperture { id, surface: 1, name: String::new(), ring: vec![[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 1.0, 1.0]], area: 1.0, height: 1.0, sill: 0.0, authored } }

    #[test]
    fn compound_host_includes_only_changed_authored_rings_still_on_that_host() {
        let before = Building { apertures: vec![aperture(2, true), aperture(3, false), aperture(4, true), aperture(5, true)], ..Default::default() };
        let mut after = before.clone();
        after.apertures[0].ring[0][0] = 1.0;
        after.apertures[1].ring[0][0] = 1.0;
        after.apertures[2].surface = 2;
        after.apertures[3].area = 2.0;
        let selected = compound_apertures(&before, &after, 1);
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].id.0, 2);
        assert_eq!(selected[0].new_vertices_m, after.apertures[0].ring);
        assert!(compound_apertures(&before, &after, 2).is_empty());
    }

    #[test]
    fn split_rehost_is_once_between_child_creation_and_host_reduction() {
        let host = Face { id: 1, zone: 1, name: "wall".into(), class: SurfaceClass::ExteriorWall, boundary: Boundary::Outdoor, sun: true, wind: true, ring: vec![[0.0, 0.0, 0.0], [0.0, 8.0, 0.0], [0.0, 8.0, 3.0], [0.0, 0.0, 3.0]], like: None };
        let mut window = aperture(2, true);
        window.ring = vec![[0.0, 6.0, 0.5], [0.0, 7.0, 0.5], [0.0, 7.0, 2.0], [0.0, 6.0, 2.0]];
        let before = Building { faces: vec![host.clone()], apertures: vec![window], ..Default::default() };
        let mut after = before.clone();
        after.faces[0].ring = vec![[0.0, 0.0, 0.0], [0.0, 4.0, 0.0], [0.0, 4.0, 3.0], [0.0, 0.0, 3.0]];
        let child = Face { id: NEW_ID, ring: vec![[0.0, 4.0, 0.0], [0.0, 8.0, 0.0], [0.0, 8.0, 3.0], [0.0, 4.0, 3.0]], like: Some(1), ..host };
        after.faces.push(child);
        after.apertures[0].surface = NEW_ID;
        let edits = ordered_edits(&before, &after);
        let created = edits.iter().position(|edit| matches!(edit, Edit::CreateFace(face) if face.id == NEW_ID)).unwrap();
        let rehost = edits.iter().position(|edit| matches!(edit, Edit::Rehost { window: 2, surface } if *surface == NEW_ID)).unwrap();
        let reduced = edits.iter().position(|edit| matches!(edit, Edit::Vertices { face: 1, .. })).unwrap();
        assert!(created < rehost && rehost < reduced);
        assert_eq!(edits.iter().filter(|edit| matches!(edit, Edit::Rehost { window: 2, .. })).count(), 1);
        assert!(edits.len() - 1 - reduced < edits.len() - 1 - rehost);
        assert!(edits.len() - 1 - rehost < edits.len() - 1 - created);
        for point in &mut after.faces[1].ring { point[0] = 1.0; }
        let off_plane = ordered_edits(&before, &after);
        let rehost = off_plane.iter().position(|edit| matches!(edit, Edit::Rehost { window: 2, .. })).unwrap();
        let reduced = off_plane.iter().position(|edit| matches!(edit, Edit::Vertices { face: 1, .. })).unwrap();
        assert!(reduced < rehost);
    }

    #[test]
    fn match_zones_split_orders_the_planner_rehost_before_the_reduced_host() {
        let host = Face { id: 1, zone: 1, name: "wall".into(), class: SurfaceClass::ExteriorWall, boundary: Boundary::Outdoor, sun: true, wind: true, ring: vec![[0.0, 0.0, 0.0], [0.0, 8.0, 0.0], [0.0, 8.0, 3.0], [0.0, 0.0, 3.0]], like: None };
        let mate = Face { id: 8, zone: 2, ring: vec![[0.0, 0.0, 0.0], [0.0, 0.0, 3.0], [0.0, 4.0, 3.0], [0.0, 4.0, 0.0]], ..host.clone() };
        let mut window = aperture(2, true);
        window.ring = vec![[0.0, 6.0, 0.5], [0.0, 7.0, 0.5], [0.0, 7.0, 2.0], [0.0, 6.0, 2.0]];
        let before = Building { faces: vec![host, mate], apertures: vec![window], ..Default::default() };
        let matched = plan::match_zones(&before);
        assert_eq!(matched.paired, 1);
        let child = matched.building.aperture(2).unwrap().surface;
        assert!(child >= NEW_ID);
        let edits = ordered_edits(&before, &matched.building);
        let created = edits.iter().position(|edit| matches!(edit, Edit::CreateFace(face) if face.id == child)).unwrap();
        let rehost = edits.iter().position(|edit| matches!(edit, Edit::Rehost { window: 2, surface } if *surface == child)).unwrap();
        let reduced = edits.iter().position(|edit| matches!(edit, Edit::Vertices { face: 1, .. })).unwrap();
        assert!(created < rehost && rehost < reduced);
        assert_eq!(edits.iter().filter(|edit| matches!(edit, Edit::Rehost { window: 2, .. })).count(), 1);
    }
}
