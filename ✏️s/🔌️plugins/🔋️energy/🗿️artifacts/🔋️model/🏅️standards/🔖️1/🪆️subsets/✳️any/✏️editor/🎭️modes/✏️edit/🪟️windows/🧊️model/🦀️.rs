//! 🧊️ Energy model editor — `model` window: the World3d viewport that renders the whole building as
//! real geometry. Every opaque `crate::model::Surface`, every `Fenestration` and every
//! `ShadingSurface` is one mesh + one pickable instance, coloured by family (or by a results overlay
//! when one is supplied); selection/hover paint is the shared `World3dHost` token palette (same as puzzle 3d).
//!
//! ✏️ Direct editing (`🧵️gestures`): the armed utility and the selection arm the host's engagement pointer on a working
//! plane; the gesture lives in this window's transient, is previewed on every render, and only a finished gesture reaches
//! the document through the editor reducer.
//!
//! 🕹️ Picking is entirely framework-owned: the scene carries
//! `domain_id = ENERGY_MODEL_INTERACTION_DOMAIN`, so the react `World3dHost` raycasts against its own
//! Three.js geometry and dispatches the framework-RESERVED `interactionSelect`/`interactionHover`
//! itself — this window declares no `canvas-pointer-down` command and owns no selection state. The
//! instance ids are the RAW `EntityId`s (`crate::editor::model::interaction::energy_target_id`), the
//! same vocabulary the artifact tree panel and the inspector address, which is the whole mechanism
//! behind "tree pick ⇄ 3d pick".
//!
//! 🎬️ The geometry itself is built by `crate::scene`, shared verbatim with the read-only viewer's
//! twin of this window (a viewer may not import through `✏️editor`).

#![allow(async_fn_in_trait)]
#![allow(clippy::too_many_arguments)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_plugin_energy_engine_scene as scene;
extern crate semio_s_artifact_energy_model_snapshot as snapshot;
extern crate semio_s_artifact_energy_model_editor_commands as editor_commands;
extern crate semio_s_artifact_energy_model_editor_config as editor_config;
extern crate semio_s_artifact_energy_model_editor_interaction as editor_interaction;
extern crate semio_s_artifact_energy_model_editor_results as editor_results;
#[cfg(test)]
extern crate semio_s_artifact_energy_model_examples as examples;
#[cfg(test)]
extern crate semio_s_plugin_energy_engine_geometry as geometry;

#[path = "🎚️config/🦀️.rs"]
pub mod config;
pub use semio_s_artifact_energy_model_editor_window_model_gestures as gestures;
pub use gestures::transient;
#[path = "🪛️utilities/🦀️.rs"]
pub mod utilities;
#[path = "🎬️actions/🦀️.rs"]
pub mod actions;
#[path = "🗓️period/🦀️.rs"]
pub mod period;
#[path = "👁️visibility/🦀️.rs"]
pub mod visibility;
#[path = "🧭️view/🦀️.rs"]
pub mod view;
#[path = "🈳️empty-state/🦀️.rs"]
pub mod empty_state;

use crate::editor_config::display_units::{Dimension, UnitSystem};
use crate::editor_interaction::{EnergyModelInteractionSnapshot, ENERGY_GRANULARITY_SURFACE, ENERGY_MODEL_INTERACTION_DOMAIN};
use crate::scene::{EnergySceneStyle, EnergySceneColors};
use semio_plugin::plugin_app_close_prelude::column;
use semio_plugin::plugin_app_close_prelude::image;
use semio_plugin::plugin_app_close_prelude::row;
use semio_plugin::plugin_app_close_prelude::text;
use semio_plugin::plugin_app_close_prelude::Buildable;
use semio_plugin::plugin_app_close_prelude::HasBase;
use semio_plugin::plugin_app_close_prelude::HasChildren;
use semio_plugin::plugin_app_close_prelude::HasStackLayout;
use semio_ui_contract::Label as SemanticLabel;
use semio_plugin::plugin_app_close_prelude::SurfaceKind as SemanticSurfaceKind;
use semio_plugin::plugin_app_close_prelude::UiText;
use semio_plugin::ActionArgDef;
use semio_plugin::ActionDefinition;
use semio_plugin::ActionKind;
use semio_plugin::BuiltNode;
use semio_plugin::InteractiveJobClassification;
use semio_ui_locale::{LocalizedLabel,Locale};
use semio_plugin::PluginAssemblyError;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use std::collections::HashMap;

//#region 🔖️Constants
pub use gestures::WINDOW_KIND_ID;
/// 📄️ This window's sole render body key.
pub const BODY_KEY: &str = "energy.model.3d";
/// 🎥️ The camera verb the react `World3dHost` dispatches on its own after every orbit/pan/zoom
/// (`worldCameraSetCameraDispatchArgs`, `🌐️World3dHost/🟦️.tsx:767`, debounced). It is NOT
/// framework-reserved: a window kind that does not declare it makes the host's dispatch land as
/// `dropped action "setCamera" ... no window kind declares it` on every gesture.
pub const SET_CAMERA_ACTION_ID: &str = semio_s_artifact_energy_model_editor_commands::SET_CAMERA_ACTION_ID;
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🌬️ The camera verb this window owns. `ActionKind::View`: a camera pose is never document data, so it
/// publishes no model mutation and never enters undo/redo.
///
/// 📐️ It declares its `camera` argument so the host's `{windowId, camera:{position,target,zoom,up?}}`
/// survives `effective_action_args` — with a non-empty arg list that function keeps ONLY declared ids,
/// so an undeclared `camera` would be filtered away before the command bridge ever sees it.
pub fn set_camera_action() -> ActionDefinition {
    let mut action = ActionDefinition::bounded_catalog(SET_CAMERA_ACTION_ID, LocalizedLabel::native("Set camera", "Kamera setzen"), ActionKind::View)
        .with_args(vec![ActionArgDef::text("camera", LocalizedLabel::native("Camera pose", "Kamerapose")).required()]);
    action.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    action
}

/// 🧱️ Stitched into the editor manifest by `crate::editor::model::create_energy_model_editor`, which
/// also binds the interaction domain through `.window_kind_interactions(...)` — the domain itself is
/// declared exactly once, next to the other manifest calls.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: Some(gestures::session::SELECT_UTILITY.into()),
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Model", "Modell"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::World3d,
        icon_id: "box".into(),
        options: WindowOptions::default(),
        actions: std::iter::once(set_camera_action()).chain(actions::window_actions()).chain(visibility::action_definitions()).collect(),
        utilities: utilities::definitions().into_iter().map(|utility| utility.id.as_str().into()).collect(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: Some(crate::snapshot::ENERGY_MODEL_DOCUMENT_SCHEMA.into()),
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🔑️ Node ids of the two children a captioned render stacks. They MUST differ: an unkeyed
/// `built_text_node` and an unkeyed stack both default to `#0`, and two `#0` siblings publish as
/// `DuplicateSiblingKey parent=#0 key=#0`, which scopes the whole `energy.model.3d` surface to a
/// render fault — the window then goes blank for as long as a caption is supplied (observed in the
/// browser the moment a run started colouring, `🗑️generated/energy-results-w1/console.txt`).
pub const CAPTION_NODE_ID: &str = "energy.model.3d.caption";
pub const CAPTION_SCENE_NODE_ID: &str = "energy.model.3d.scene";
/// 🏛️ The legend column that hosts the caption line and — when the render carries result bounds —
/// the ramp strip. It takes the FIRST root-child slot the bare caption used to take.
pub const LEGEND_NODE_ID: &str = "energy.model.3d.legend";
pub const LEGEND_STRIP_NODE_ID: &str = "energy.model.3d.legend.strip";
pub const LEGEND_RANK_HELP_NODE_ID: &str = "energy.model.3d.legend.rank-help";
pub const LEGEND_MINIMUM_NODE_ID: &str = "energy.model.3d.legend.minimum";
pub const LEGEND_MAXIMUM_NODE_ID: &str = "energy.model.3d.legend.maximum";
/// 🔖️ `{prefix}{band index}` — one id per swatch, so eight siblings never collide on `#0`.
pub const LEGEND_SWATCH_NODE_ID_PREFIX: &str = "energy.model.3d.legend.band.";

fn caption_error(reason: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new("energy.model.3d.caption", reason)
}

/// 🎨️ One ramp band as a rendered rectangle.
///
/// 🧱️ Why an `Image` and not a coloured box: the UI contract's `Component` set is closed (19 variants,
/// no badge/chip/swatch) and `StyleSpec` is "closed enums over ui_styling tokens, never raw values" —
/// there is no node-level `background`, and `TextProps::data_attributes` is a payload-packing device
/// the react `TextView` never renders as DOM attributes. `ImageProps::src` is the ONE lane that
/// carries a plugin-chosen colour into a rendered rectangle in both targets (react's `ImageView`
/// passes `src` through verbatim; the wgpu target maps it to `UiImageNode`). An inline SVG data URI
/// is ~160 bytes, well inside `UI_TEXT_MAX_BYTES` (512), and `<`/`>`/`#` are percent-encoded so the
/// URI needs no base64 dependency and is valid without relying on lenient parsing.
pub fn legend_swatch_src(hex: &str) -> String {
    format!(
        "data:image/svg+xml,%3Csvg%20xmlns='http://www.w3.org/2000/svg'%20width='18'%20height='12'%3E%3Crect%20width='18'%20height='12'%20fill='%23{}'/%3E%3C/svg%3E",
        hex.trim_start_matches('#')
    )
}

/// 🔽️ The ramp strip: `min` · eight swatches low→high · `max`. The colours come from
/// `crate::editor::model::results::legend_bands()`, which is the SAME array `band_color` indexes to
/// paint the meshes, so the strip can never describe a ramp the scene is not using.
fn legend_strip(minimum: f64, maximum: f64,locale:Locale,energy:&str) -> UiAssemblyResult<BuiltNode> {
    let (low, high) = crate::editor_results::legend_bounds_labels(minimum, maximum);
    let high = high.replace("kWh", energy);
    let (low,high)=match locale{Locale::En=>(low,high),Locale::De=>(low.replace('.',","),high.replace('.',","))};
    let cell = |id: &str, value: String| -> UiAssemblyResult<BuiltNode> {
        let label = SemanticLabel::try_from(value).map_err(|_| caption_error("a legend bound exceeds its UI label bound"))?;
        text(label).try_id(id).map_err(|_| caption_error("a legend bound node id was refused"))?.try_build().map_err(|_| caption_error("a legend bound node was refused"))
    };
    let mut children = vec![cell(LEGEND_MINIMUM_NODE_ID, low)?];
    for (index, band) in crate::editor_results::legend_bands().into_iter().enumerate() {
        let source = UiText::try_from_string(legend_swatch_src(band)).map_err(|_| caption_error("a legend swatch source exceeds its UI text bound"))?;
        children.push(
            image(source)
                .decorative()
                .try_id(format!("{LEGEND_SWATCH_NODE_ID_PREFIX}{index}"))
                .map_err(|_| caption_error("a legend swatch node id was refused"))?
                .try_build()
                .map_err(|_| caption_error("a legend swatch node was refused"))?,
        );
    }
    children.push(cell(LEGEND_MAXIMUM_NODE_ID, high)?);
    row()
        .try_id(LEGEND_STRIP_NODE_ID)
        .map_err(|_| caption_error("the legend strip node id was refused"))?
        .try_label(match locale{Locale::En=>"Result scale, low to high",Locale::De=>"Ergebnisskala, niedrig bis hoch"})
        .map_err(|_| caption_error("the legend strip label was refused"))?
        .try_children(children)
        .map_err(|_| caption_error("the legend strip children were refused"))?
        .try_build()
        .map_err(|_| caption_error("the legend strip was refused"))
}

/// 🏷️ Places the results legend above the world scene — fem3d's `📊️results/🦀️.rs::with_caption`
/// shape, plus the explicit sibling ids that shape is missing, plus the ramp strip when the render
/// knows the bounds the ramp was normalized over. `bounds` is `None` for a caption that names no
/// numeric scale, and the whole legend is absent when there is no overlay at all.
fn with_caption(scene: BuiltNode, caption: &str, bounds: Option<(f64, f64)>,locale:Locale,energy:&str) -> UiAssemblyResult<BuiltNode> {
    let caption = SemanticLabel::try_from(caption.to_string()).map_err(|_| caption_error("the scene caption exceeds its UI label bound"))?;
    let label = text(caption)
        .try_id(CAPTION_NODE_ID)
        .map_err(|_| caption_error("the caption node id was refused"))?
        .try_build()
        .map_err(|_| caption_error("the caption node was refused"))?;
    let mut legend = column().try_id(LEGEND_NODE_ID).map_err(|_| caption_error("the legend node id was refused"))?.try_child(label).map_err(|_| caption_error("the caption child was refused"))?;
    if let Some((minimum, maximum)) = bounds {
        legend = legend.try_child(legend_strip(minimum, maximum,locale,energy)?).map_err(|_| caption_error("the legend strip child was refused"))?;
        let explanation = match locale { Locale::En => "Colours rank the run’s surfaces; equal colour steps do not mean equal energy differences. The endpoints show the smallest and largest values.", Locale::De => "Die Farben ordnen die Flächen des Laufs nach Rang; gleiche Farbschritte bedeuten keine gleichen Energieunterschiede. Die Endpunkte zeigen den kleinsten und größten Wert." };
        let explanation = SemanticLabel::try_from(explanation.to_string()).map_err(|_| caption_error("the legend explanation exceeds its UI label bound"))?;
        let explanation = text(explanation).try_id(LEGEND_RANK_HELP_NODE_ID).map_err(|_| caption_error("the legend explanation id was refused"))?.try_build().map_err(|_| caption_error("the legend explanation was refused"))?;
        legend = legend.try_child(explanation).map_err(|_| caption_error("the legend explanation child was refused"))?;
    }
    let legend = legend.try_build().map_err(|_| caption_error("the legend node was refused"))?;
    let scene_stack = column()
        .grow(true)
        .try_id(CAPTION_SCENE_NODE_ID)
        .map_err(|_| caption_error("the captioned scene stack id was refused"))?
        .try_child(scene)
        .map_err(|_| caption_error("the captioned scene child was refused"))?
        .try_build()
        .map_err(|_| caption_error("the captioned scene stack was refused"))?;
    column()
        .grow(true)
        .try_children([legend, scene_stack])
        .map_err(|_| caption_error("the caption children were refused"))?
        .try_build()
        .map_err(|_| caption_error("the caption node was refused"))
}

/// ✏️ Real `Model -> World3d surface`. `overlay` maps a raw entity id to an rgb triple that REPLACES
/// that entity's family swatch (the results colouring lane); `caption` is the legend line drawn above
/// the viewport. Both `None` is the plain model view the edit-mode layout renders.
pub fn render(model: &impl crate::scene::EnergySceneModel, interaction: &EnergyModelInteractionSnapshot, overlay: Option<&dyn EnergySceneColors>, caption: Option<&str>,locale:Locale) -> UiAssemblyResult<BuiltNode> {
    render_with_camera(model, interaction, overlay, caption, None,locale)
}

/// 🖼️ The same render, plus the addressed window's RETAINED orbit pose when it has one
/// (`config::current`). `None` keeps the model-derived camera and lets `fit_json` frame the model
/// once; `Some` republishes exactly the pose the host last sent, which
/// `shouldReattachWorldViewportCamera` recognizes as its own echo and therefore does NOT reattach —
/// so a re-render never yanks a camera the user just moved.
pub fn render_with_camera(
    model: &impl crate::scene::EnergySceneModel,
    interaction: &EnergyModelInteractionSnapshot,
    overlay: Option<&dyn EnergySceneColors>,
    caption: Option<&str>,
    camera: Option<&config::EnergyModelWindowConfig>,
    locale:Locale,
) -> UiAssemblyResult<BuiltNode> {
    render_with_legend(model, interaction, overlay, caption, None, camera,locale)
}

/// 🔼️ The same render again, plus the `(min, max)` the results ramp was normalized over. With
/// `bounds` the caption line grows the 8-swatch ramp strip underneath it; without them (and with a
/// caption that names no scale) only the caption line is drawn. `bounds` is ignored when there is no
/// caption at all — no overlay, no legend, exactly the bare viewport the edit layout renders.
pub fn render_with_legend(
    model: &impl crate::scene::EnergySceneModel,
    interaction: &EnergyModelInteractionSnapshot,
    overlay: Option<&dyn EnergySceneColors>,
    caption: Option<&str>,
    bounds: Option<(f64, f64)>,
    camera: Option<&config::EnergyModelWindowConfig>,
    locale:Locale,
) -> UiAssemblyResult<BuiltNode> {
    render_editing(model, interaction, overlay, caption, bounds, camera, locale, UnitSystem::Si, None)
}

/// ✏️ The legend render with the armed tool's engagement and gesture preview.
#[allow(clippy::too_many_arguments)]
pub fn render_editing(
    model: &impl crate::scene::EnergySceneModel,
    interaction: &EnergyModelInteractionSnapshot,
    overlay: Option<&dyn EnergySceneColors>,
    caption: Option<&str>,
    bounds: Option<(f64, f64)>,
    camera: Option<&config::EnergyModelWindowConfig>,
    locale: Locale,
    system: UnitSystem,
    editing: Option<Editing<'_>>,
) -> UiAssemblyResult<BuiltNode> {
    let hidden = camera.map_or(&[][..], |window| window.hidden_zones.as_slice());
    let visible = visibility::Visible::new(model, hidden);
    let building = editing.map(|_| gestures::building::Building { concealed: hidden.to_vec(), ..gestures::building::Building::of(model) });
    let shown = building.as_ref().map_or_else(|| interaction.clone(), |building| grabbable(building, interaction));
    let style = EnergySceneStyle { selected_ids: &shown.selected_ids, hovered_ids: &shown.hovered_ids, overlay };
    let mut scene = visible.scene(&style, Some((ENERGY_MODEL_INTERACTION_DOMAIN, ENERGY_GRANULARITY_SURFACE)));
    if let Some(window) = camera {
        view::apply(&mut scene, window);
    }
    let mut refused = None;
    if let (Some(editing), Some(building)) = (editing, building.as_ref()) {
        refused = engage(&mut scene, building, editing, &visible.selection(&selected_entities(interaction)), locale);
    }
    let notice = crate::scene::budget::notice(crate::scene::budget::fit(&mut scene.meshes_json, &mut scene.instances_json), locale);
    let caption = match (visible.caption(caption, locale), notice) {
        (Some(caption), Some(notice)) => Some(format!("{caption} · {notice}")),
        (caption, notice) => caption.or(notice),
    };
    let caption = match refused.filter(|refusal| *refusal == gestures::building::Refusal::HiddenZoneOverlaps) {
        Some(refusal) => Some(caption.map_or_else(|| refusal.message(locale).to_string(), |caption| format!("{} · {caption}", refusal.message(locale)))),
        None => caption,
    };
    let node = semio_plugin::scene_surface(BODY_KEY, SemanticSurfaceKind::World3d, &scene, semio_plugin::surface_name(locale, "Model view", "Modellansicht"), None)?;
    match caption {
        Some(caption) => with_caption(node, &caption, bounds,locale,system.symbol(Dimension::Energy)),
        None => Ok(node),
    }
}
/// ✏️ The armed tool and the gesture state of the rendered window.
#[derive(Clone, Copy)]
pub struct Editing<'a> {
    pub state: &'a transient::EnergyModelWindowTransient,
    pub tool: gestures::session::Tool,
}

fn selected_entities(interaction: &EnergyModelInteractionSnapshot) -> Vec<u32> {
    interaction.selected_ids.iter().filter_map(|id| id.parse().ok()).collect()
}

/// 🧷️ The selection the host hit-tests a press against: a selected zone also lights and grabs its surfaces.
fn grabbable(building: &gestures::building::Building, interaction: &EnergyModelInteractionSnapshot) -> EnergyModelInteractionSnapshot {
    let selected = selected_entities(interaction);
    let mut ids = interaction.selected_ids.clone();
    ids.extend(building.faces.iter().filter(|face| selected.contains(&face.zone)).map(|face| crate::scene::energy_scene_target_id(crate::model::EntityId(face.id))));
    EnergyModelInteractionSnapshot { selected_ids: ids, hovered_ids: interaction.hovered_ids.clone() }
}

fn preview_json(marks: &[gestures::session::Mark]) -> Option<String> {
    use gestures::session::Mark;
    let point = |at: [f64; 3]| format!("[{},{},{}]", at[0], at[1], at[2]);
    let items: Vec<String> = marks
        .iter()
        .map(|mark| match mark {
            Mark::Segment { from, to, bad } => format!("{{\"kind\":\"segment\",\"tone\":\"{}\",\"from\":{},\"to\":{}}}", tone(*bad), point(*from), point(*to)),
            Mark::Point { at, bad } => format!("{{\"kind\":\"point\",\"tone\":\"{}\",\"position\":{}}}", tone(*bad), point(*at)),
        })
        .collect();
    (!items.is_empty()).then(|| format!("[{}]", items.join(",")))
}

fn tone(bad: bool) -> &'static str {
    if bad { "danger" } else { "primary" }
}

/// 🕹️ Arms the host's engagement pointer and paints the preview of the open gesture into `scene`.
pub fn engage(scene: &mut semio_plugin::World3dScene, building: &gestures::building::Building, editing: Editing<'_>, selection: &[u32], locale: Locale) -> Option<gestures::building::Refusal> {
    use gestures::session::{self, Engagement};
    let plane = |origin, x_axis, y_axis| semio_plugin::World3dWorkingPlane { origin, x_axis, y_axis };
    match session::engagement(editing.state, building, editing.tool, selection) {
        Engagement::None => {}
        Engagement::Everywhere { origin, x_axis, y_axis } => scene.selection_json = semio_plugin::world3d_selection_json_engaged(&scene.selection_json, &plane(origin, x_axis, y_axis), true),
        Engagement::OnSelection { origin, x_axis, y_axis } => scene.selection_json = semio_plugin::world3d_selection_json_engaged_on_selection(&scene.selection_json, &plane(origin, x_axis, y_axis)),
    }
    if editing.state.tool == editing.tool.id() && (editing.state.held || !editing.state.points.is_empty()) {
        if let Some(open) = scene.selection_json.strip_suffix('}') {
            scene.selection_json = format!("{open},\"engagementGesture\":true}}");
        }
    }
    let preview = session::preview(editing.state, building, editing.tool, selection, locale);
    scene.engagement_preview_json = preview_json(&preview.marks);
    empty_state::attach(&mut scene.selection_json, building.zones.len(), editing.tool, locale);
    preview.refusal
}

/// 🔎️ Paints each surface directly from bounded reads of the retained original result publication.
pub fn render_indexed<S:crate::editor_results::indexed::EnergyResultSource>(model:&impl crate::scene::EnergySceneModel,interaction:&EnergyModelInteractionSnapshot,results:Option<&crate::editor_results::indexed::IndexedEnergyResults<S>>,field:crate::editor_config::ResultField,locale:semio_ui_locale::Locale,camera:Option<&config::EnergyModelWindowConfig>,system:UnitSystem,editing:Option<Editing<'_>>)->UiAssemblyResult<BuiltNode>{
 struct Colors<'a,S:crate::editor_results::indexed::EnergyResultSource>{results:&'a crate::editor_results::indexed::IndexedEnergyResults<S>,field:crate::editor_config::ResultField}
 impl<S:crate::editor_results::indexed::EnergyResultSource> EnergySceneColors for Colors<'_,S>{fn color(&self,id:u32)->Option<[f64;3]>{self.results.color(id,self.field)}}
 let colors=results.map(|results|Colors{results,field});let caption=results.map(|results|results.caption_in(field,system,locale));let bounds=results.map(|results|{let[low,high]=results.bounds(field).map(|value|system.convert(Dimension::Energy,value));(low,high)});
 render_editing(model,interaction,colors.as_ref().map(|colors|colors as &dyn EnergySceneColors),caption.as_deref(),bounds,camera,locale,system,editing)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
