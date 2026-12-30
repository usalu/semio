//! 🎬️ EN 1996 structural scene: the pure projection of the masonry snapshot and its check report to the locale-free `StructuralScene`, its `Diagram2d` set and its drag handles. See [`semio_s_plugin_norm_structural_scene`].

extern crate semio_s_artifact_norm_en1996_model as model;
extern crate semio_s_artifact_norm_en1996_schema as schema;
extern crate semio_s_artifact_norm_en1996_scene_kit as kit;
extern crate semio_s_artifact_norm_en1996_scene_layout as layout;
extern crate semio_s_artifact_norm_en1996_scene_profile as profile;
extern crate semio_s_plugin_norm_compliance as norm;
extern crate semio_s_plugin_norm_mechanics as mechanics;
extern crate semio_s_plugin_norm_structural_scene as scene;

use schema::checks::masonry;

#[path = "🎞️tracks/🦀️.rs"]
pub mod tracks;

#[path = "🧱️walls/🦀️.rs"]
mod walls;

#[path = "🧩️bond/🦀️.rs"]
mod bond;

#[path = "🏋️loads/🦀️.rs"]
mod loads;

#[path = "🔩️reinforcement/🦀️.rs"]
mod reinforcement;

#[path = "🌀️lateral/🦀️.rs"]
mod lateral;

#[path = "🧩️members/🦀️.rs"]
pub mod members;

#[path = "🧭️spreading/🦀️.rs"]
pub mod spreading;

#[path = "🔥️isotherms/🦀️.rs"]
pub mod isotherms;

#[path = "📉️reduction/🦀️.rs"]
pub mod reduction;

#[path = "📐️yield-lines/🦀️.rs"]
mod yield_lines;

#[path = "🏹️arching/🦀️.rs"]
mod arching;

#[path = "🪚️details/🦀️.rs"]
mod details;

#[path = "🥞️diaphragm/🦀️.rs"]
mod diaphragm;

#[path = "🗂️cases/🦀️.rs"]
pub mod cases;

#[path = "🕹️handles/🦀️.rs"]
pub mod handles;
pub use handles::{handles, shown_handles};

#[path = "../🖐️handcrafted/📐️drawings/🦀️.rs"]
pub mod handcrafted;

use kit::{entities_of, entity_dependencies, Out};
pub use kit::{load_case_text, pick_load_case};
use layout::Layout;
use scene::projection_kit::Placement;
use model::En1996Snapshot;
use norm::CheckReport;
use scene::projection::{project_whole, Fragment, Kit, KitDoc, Part, ProjectionContext, SceneKit, ViewKey, ViewOptions, ViewValue};
use scene::projection_kit;
use scene::tessellation::Lod;
use scene::{live_scene, EntityRef, LocalizedCopy, SceneRevision, StructuralScene};
use std::collections::BTreeMap;

/// 🎯️ Everything one projection reads: the document, its settled report, the persisted placements and the revision stamp.
#[derive(Clone, Copy)]
pub struct SceneInput<'a> {
    pub document: &'a En1996Snapshot,
    pub report: &'a CheckReport,
    pub placements: &'a [Placement],
    pub revision: SceneRevision,
    pub load_case: Option<&'a str>,
}

/// 🧱️ Number of bond units in the projected document before further walls use joint lines only.
pub const UNIT_BUDGET: usize = 3_000;

/// 🧱️ Number of bed-joint lines, besides those of the walls with bond units, before further walls carry no bond entity.
pub const JOINT_BUDGET: usize = 3_000;

/// 👁️ The view options that show the load case `load_case`; without one every wall shows its first load case.
pub fn view_showing(load_case: Option<&str>) -> ViewOptions {
    ViewOptions::default().with_some(ViewKey::Combination, load_case.map(|id| ViewValue::Id(id.to_owned())))
}

/// 🎬️ The complete scene of one document revision: deterministic, locale-free, validated by the golden and law tests; the same fragments the live scene assembles per wall.
pub fn project(input: &SceneInput) -> StructuralScene {
    project_whole::<En1996Kit>(&KitDoc { snapshot: input.document, placements: input.placements, view: &view_showing(input.load_case) }, input.report, input.revision.clone())
}

/// 🧩️ The part of the scene of `input` that belongs to `part`; `input.report` may be restricted to the rows the part reads. A wall or chase with a number outside its schema bound keeps its place in the layout but is not drawn.
pub fn fragment(input: &SceneInput, part: Part<'_>) -> Fragment {
    let layout = Layout::of(input.document, input.placements);
    let drawn = kit::drawable(input.document);
    let input = &SceneInput { document: &drawn, report: input.report, placements: input.placements, revision: input.revision, load_case: input.load_case };
    let mut out = Out::scoped(part);
    walls::project(input, &layout, &mut out);
    bond::project(input, &layout, &mut out);
    loads::project(input, &layout, &mut out);
    reinforcement::project(input, &layout, &mut out);
    members::project(input, &layout, &mut out);
    spreading::project(input, &layout, &mut out);
    isotherms::project(input, &layout, &mut out);
    reduction::project(input, &layout, &mut out);
    yield_lines::project(input, &layout, &mut out);
    arching::project(input, &layout, &mut out);
    details::project(input, &layout, &mut out);
    diaphragm::project(input, &layout, &mut out);
    lateral::project(input, &layout, &mut out);
    tracks::project(input, &layout, &mut out);
    cases::project(input, &layout, &mut out);
    scene::projection_kit::highlight_owners(out.into_fragment(), input.report, part)
}

/// 🧲️ The live-scene contract of EN 1996, delegating to the modules above.
#[derive(Default)]
pub struct En1996Kit;

fn input_of<'a>(doc: &KitDoc<'a, En1996Snapshot>, report: &'a CheckReport) -> SceneInput<'a> {
    SceneInput { document: doc.snapshot, report, placements: doc.placements, revision: SceneRevision { document_seq: 0, report_seq: 0 }, load_case: doc.view.combination() }
}

impl SceneKit for En1996Kit {
    type Snapshot = En1996Snapshot;

    fn basis(doc: &KitDoc<'_, En1996Snapshot>) -> Option<scene::projection::Basis> {
        Some(scene::projection::Basis::new(norm::NormFamilyId::En1996, doc.snapshot.annex))
    }

    fn entities(snapshot: &En1996Snapshot) -> Vec<EntityRef> {
        entities_of(snapshot)
    }

    fn dependencies(snapshot: &En1996Snapshot, id: &str) -> Vec<String> {
        entity_dependencies(snapshot, id)
    }

    fn fragment(doc: &KitDoc<'_, En1996Snapshot>, rows: &CheckReport, part: Part<'_>) -> Fragment {
        fragment(&input_of(doc, rows), part)
    }

    fn finish(doc: &KitDoc<'_, En1996Snapshot>, summary_only: &CheckReport, scene: &mut StructuralScene) {
        kit::finish(scene, summary(&input_of(doc, summary_only)));
        details::highlight_annex_e(scene);
    }

    fn site_stamps(doc: &KitDoc<'_, En1996Snapshot>) -> BTreeMap<String, String> {
        let (tiers, overlaid) = (bond::tiers(doc.snapshot), kit::overlaid(doc.snapshot));
        doc.snapshot.walls.iter().filter_map(|wall| {
            let stamp = [(tiers.detailed.contains(wall.id.as_str()), "bond"), (tiers.jointed.contains(wall.id.as_str()) && !tiers.detailed.contains(wall.id.as_str()), "joints"), (overlaid.contains(wall.id.as_str()), "overlay")].into_iter().filter(|(on, _)| *on).map(|(_, name)| name).collect::<Vec<_>>().join("+");
            (!stamp.is_empty()).then(|| (wall.id.clone(), stamp))
        }).collect()
    }

    fn layout_stamps(doc: &KitDoc<'_, En1996Snapshot>) -> BTreeMap<String, String> {
        let layout = Layout::of(doc.snapshot, doc.placements);
        doc.snapshot.walls.iter().filter_map(|w| layout.pose(&w.id).map(|pose| (w.id.clone(), format!("{pose:?}")))).chain(doc.snapshot.cases.iter().filter_map(|c| layout.case(&c.id).map(|pose| (c.id.clone(), format!("{pose:?}"))))).collect()
    }
}

live_scene!(pub mod live = Kit<En1996Kit>);

/// ⚡️ The scene editor and viewer paint: per-wall fragments from the retained live scene, so an edit re-projects only the walls it touches; a projection the validator refuses falls back to the plain pass.
pub fn live_scene_of(document: &En1996Snapshot, report: &CheckReport) -> StructuralScene {
    live_scene_showing(document, report, None)
}

/// 🏋️ [`live_scene_of`] with the load case the selection names: its floor span is drawn on every wall that has it.
pub fn live_scene_showing(document: &En1996Snapshot, report: &CheckReport, load_case: Option<&str>) -> StructuralScene {
    let placements = projection_kit::placements_of(document);
    let revision = projection_kit::revision_of(document, &placements, report);
    let ctx = ProjectionContext::new(revision.document_seq, Lod::Lod1);
    live::scene(&KitDoc { snapshot: document, placements: &placements, view: &view_showing(load_case) }, report, &ctx).unwrap_or_else(|refused| scene::projection::refusal::noted(project(&SceneInput { document, report, placements: &placements, revision, load_case }), &refused, &[]))
}

/// 🏋️ The wall and the id of the load case the selection names; a selected wall is asked before the others, because load case ids repeat from wall to wall.
pub fn chosen_load_case<'a>(document: &'a En1996Snapshot, selected: &[String]) -> Option<(&'a str, &'a str)> {
    let picked = |wall: &model::MasonryWall| selected.iter().any(|id| projection_kit::base_id(id) == wall.id);
    let chosen = |wall: &'a model::MasonryWall| kit::selected_load_case(wall, selected).map(|(_, case)| (wall.id.as_str(), case.id.as_str()));
    document.walls.iter().filter(|wall| picked(wall)).find_map(chosen).or_else(|| document.walls.iter().find_map(chosen))
}

fn summary(input: &SceneInput) -> LocalizedCopy {
    let d = input.document;
    let worst = projection_kit::worst_percent(input.report);
    let openings: usize = d.walls.iter().map(|w| w.openings.len()).sum();
    let count = |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    let (walls, storeys) = (d.walls.len(), d.storeys as usize);
    LocalizedCopy::new(
        format!("EN 1996 masonry model with {}, {} and {}; worst utilisation {worst}.", count(walls, "wall", "walls"), count(openings, "opening", "openings"), count(storeys, "storey", "storeys")),
        format!("EN-1996-Mauerwerksmodell mit {}, {} und {}; größte Ausnutzung {worst}.", count(walls, "Wand", "Wänden"), count(openings, "Öffnung", "Öffnungen"), count(storeys, "Geschoss", "Geschossen")),
    )
}

#[cfg(test)]
extern crate semio_s_artifact_norm_en1996_scene_diagrams as diagrams;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod unit;

#[cfg(test)]
#[path = "🧪️tests/🔬️live/🦀️.rs"]
mod live_law;

#[cfg(test)]
#[path = "🧪️tests/🌍️web-page/🦀️.rs"]
mod web_page_law;

#[cfg(test)]
#[path = "🧪️tests/🗂️cases/🦀️.rs"]
mod case_law;
