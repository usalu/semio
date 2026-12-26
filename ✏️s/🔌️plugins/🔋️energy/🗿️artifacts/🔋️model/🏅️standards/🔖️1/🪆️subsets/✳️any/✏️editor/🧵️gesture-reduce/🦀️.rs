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
use std::collections::HashMap;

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
    let mint = |provisional: u32, next: &mut u32, ids: &mut HashMap<u32, EntityId>| {
        let id = EntityId(*next);
        *next += 1;
        ids.insert(provisional, id);
        id
    };
    let known = |id: u32, ids: &HashMap<u32, EntityId>| if id >= NEW_ID { ids.get(&id).copied().unwrap_or(EntityId(id)) } else { EntityId(id) };
    let polygon = |window: u32, ring: Vec<[f64; 3]>| -> EnergyModelMutation { crate::fenestration_geometry_mutations::replace_fenestration_vertices(EntityId(window), ring) };
    for edit in after.edits(before) {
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
            Edit::Vertices { face, ring } => steps.push(crate::surface_properties_mutations::replace_surface_vertices(known(face, &ids), ring)),
            Edit::RemoveWindow(window) => steps.push(crate::fenestration_mutations::delete_fenestration(EntityId(window))),
            Edit::Rehost { window, surface } => steps.push(crate::fenestration_mutations::change_fenestration_surface(EntityId(window), known(surface, &ids))),
            Edit::Window { id, ring, area, height, sill } => {
                if let Some(old) = before.aperture(id) {
                    if (old.area - area).abs() > 1e-9 { steps.push(crate::fenestration_geometry_mutations::change_fenestration_area(EntityId(id), area)); }
                    if (old.height - height).abs() > 1e-9 { steps.push(crate::fenestration_geometry_mutations::change_fenestration_height(EntityId(id), height)); }
                    if (old.sill - sill).abs() > 1e-9 { steps.push(crate::fenestration_geometry_mutations::change_fenestration_sill_height(EntityId(id), sill)); }
                    if old.ring != ring || !old.authored { steps.push(polygon(id, ring)); }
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
    let tool = Tool::of(view.and_then(|view| view.active_utility_id.as_deref()));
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
