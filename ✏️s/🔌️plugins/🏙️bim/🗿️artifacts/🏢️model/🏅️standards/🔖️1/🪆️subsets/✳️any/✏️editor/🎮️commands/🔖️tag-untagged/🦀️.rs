//! 🔖️ `tagUntagged`: places a tag on every element of the chosen categories on the working storey, or in the detail view shown, that has none there. Each tag stands at the reference point of its element
//! (offset zero), reads what the tag tool would read, and all of them are one history row, preceded by the standard annotation style in a model without one. Hidden elements are left alone.

use crate::editor::bim::commands::clipboard_actions::working_storey;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::admitted;
use semio_s_artifact_bim_model_entities::editor::bim::entities::id_taken;
use semio_s_artifact_bim_model_entities::editor::bim::entities::notations::standard_style;
use semio_s_artifact_bim_model_kit::editor::bim::kit::{fault, IdMint};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan;
use semio_s_artifact_bim_model_move_storey::editor::bim::clipboard::visible;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::annotation_layout::anchors::reference_point;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{AnnotationHost, OpeningKind, Point2, TagCategory};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{ModelSnapshot, Tag};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault};
use std::collections::BTreeSet;
use value_derive::{FromValue, ToValue};

/// 🚫️ Every element of the categories already has a tag, or there is none.
pub const NONE_UNTAGGED: &str = "bim.tag.none-untagged";
/// 🚫️ A named category is no taggable one.
pub const CATEGORY_UNKNOWN: &str = "bim.tag.category-unknown";
/// 🗂️ The taggable categories, in the order their tags are written; `all` or no category stands for every one.
pub const CATEGORIES: &[&str] = &["doors", "windows", "openings", "walls", "curtain-walls", "columns", "beams", "slabs", "roofs", "stairs", "railings", "spaces", "grids"];

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "tag-untagged")]
pub struct TagUntagged {
    pub categories: Vec<String>,
}

/// 🗃️ The ids of `category` that stand on `storey`, in id order; grid lines stand on every storey of their building.
fn elements_of(snapshot: &ModelSnapshot, category: &str, storey: &str) -> Vec<String> {
    macro_rules! on_storey {
        ($collection:ident) => {
            snapshot.$collection.iter().filter(|(_, row)| row.storey == storey).map(|(id, _)| id.clone()).collect()
        };
    }
    let openings = |wanted: fn(&OpeningKind) -> bool| -> Vec<String> {
        let stands = |host: &str| snapshot.walls.get(host).map(|row| &row.storey).or_else(|| snapshot.curtain_walls.get(host).map(|row| &row.storey)).is_some_and(|found| found == storey);
        snapshot.openings.iter().filter(|(_, row)| wanted(&row.kind) && stands(&row.host)).map(|(id, _)| id.clone()).collect()
    };
    match category {
        "doors" => openings(|kind| matches!(kind, OpeningKind::Door { .. })),
        "windows" => openings(|kind| matches!(kind, OpeningKind::Window { .. })),
        "openings" => openings(|kind| matches!(kind, OpeningKind::Void { .. })),
        "walls" => on_storey!(walls),
        "curtain-walls" => on_storey!(curtain_walls),
        "columns" => on_storey!(columns),
        "beams" => on_storey!(beams),
        "slabs" => on_storey!(slabs),
        "roofs" => on_storey!(roofs),
        "stairs" => on_storey!(stairs),
        "railings" => on_storey!(railings),
        "spaces" => on_storey!(spaces),
        "grids" => {
            let building = snapshot.storeys.get(storey).map(|row| row.building.as_str());
            snapshot.grids.iter().filter(|(_, row)| Some(row.building.as_str()) == building).map(|(id, _)| id.clone()).collect()
        }
        _ => Vec::new(),
    }
}

/// 🎯️ What a new tag of `category` reads, as the tag tool chooses it.
fn read_of(category: &str) -> TagCategory {
    match category {
        "spaces" => TagCategory::Number,
        "doors" | "windows" | "openings" => TagCategory::Type,
        _ => TagCategory::Name,
    }
}

/// 📌️ Where the tags go and the storey whose elements they name: the detail plan shown, else the working storey.
fn host_of(snapshot: &ModelSnapshot, ctx: &BimDispatchCtx) -> Option<(AnnotationHost, String)> {
    let detail = (ctx.window_kind == plan::WINDOW_KIND_ID).then(|| plan::active_view(snapshot, &ctx.plan)).flatten().filter(|id| snapshot.views.get(id).is_some_and(|view| view.detail_of.is_some()));
    let storey = working_storey(snapshot, ctx)?;
    Some((detail.map_or_else(|| AnnotationHost::on_storey(&storey), |view| AnnotationHost::View { view }), storey))
}

pub fn handle(payload: &TagUntagged, doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let snapshot = doc.snapshot;
    if let Some(unknown) = payload.categories.iter().find(|name| *name != "all" && !CATEGORIES.contains(&name.as_str())) {
        return Err(fault(CATEGORY_UNKNOWN, format!("\"{unknown}\" is no taggable category")));
    }
    let every = payload.categories.is_empty() || payload.categories.iter().any(|name| name == "all");
    let (on, storey) = host_of(snapshot, ctx).ok_or_else(|| fault("bim.create.storey-missing", "there is no storey to tag"))?;
    let tagged: BTreeSet<&str> = snapshot.tags.values().filter(|tag| tag.on == on).map(|tag| tag.element.as_str()).collect();
    let mut mint = IdMint::seeded(doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str()));
    let mut mutations = Vec::new();
    let mut wanted = Vec::new();
    for category in CATEGORIES.iter().filter(|category| every || payload.categories.iter().any(|name| name == *category)) {
        let found = elements_of(snapshot, category, &storey);
        wanted.extend(visible(snapshot, ctx, &found).into_iter().filter(|id| !tagged.contains(id.as_str()) && reference_point(snapshot, id).is_some()).map(|id| (id, read_of(category))));
    }
    if wanted.is_empty() {
        return Err(fault(NONE_UNTAGGED, "every element of these categories is already tagged"));
    }
    let style = snapshot.annotation_styles.keys().next().cloned().unwrap_or_else(|| {
        let id = mint.mint("annotation-style", |id| id_taken(snapshot, id));
        let name = format!("{} 1", ctx.labels().unwrap_or(&BimLabels::NATIVE_EN).kind_annotation_style.as_str());
        mutations.push(ModelMutation::CreateAnnotationStyle(semio_s_artifact_bim_model_mut_any_94::standards::v1::subsets::any::schema::mutations::create_annotation_style::CreateAnnotationStyle { id: id.clone(), annotation_style: standard_style(&name) }));
        id
    });
    let count = wanted.len();
    for (element, category) in wanted {
        let id = mint.mint("tag", |id| id_taken(snapshot, id));
        let tag = Tag { on: on.clone(), element, category, offset: Point2 { x: 0.0, y: 0.0 }, style: style.clone() };
        mutations.push(ModelMutation::CreateTag(semio_s_artifact_bim_model_mut_any_139::standards::v1::subsets::any::schema::mutations::create_tag::CreateTag { id, tag }));
    }
    admitted(&mutations).map_err(|refused| refused.params.into_iter().fold(fault(refused.code, "too many tags for one step"), |fault, (name, value)| fault.with_param(name, value)))?;
    let mut emit = Emit::mutations(mutations);
    if let Some(labels) = ctx.labels() {
        emit.effects.push(Effect::Notify { message: BimLabels::counted(labels.tags_placed, count) });
    }
    Ok(emit)
}
