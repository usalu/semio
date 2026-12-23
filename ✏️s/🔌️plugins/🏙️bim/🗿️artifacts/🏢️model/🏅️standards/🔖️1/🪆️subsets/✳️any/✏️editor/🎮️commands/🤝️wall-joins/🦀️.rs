//! 🤝️ The wall join commands: `joinWalls` lets both ends of the selected walls join by their geometry again, `unjoinWalls` stops them from joining, `attachWallBases` stands them on a slab
//! and `detachWalls` frees their top and base from the surfaces they follow. Each is one history row and acts only on the walls the window shows.

use semio_s_artifact_bim_model_move_storey::editor::bim::clipboard::visible;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_entities::editor::bim::entities::fields_of;
use semio_s_artifact_bim_model_entities::editor::bim::entities::kind_of;
use semio_s_artifact_bim_model_entities::editor::bim::entities::wall_sweeps::{write_base_slab, write_top_attach};
use semio_s_artifact_bim_model_kit::editor::bim::kit::fault;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::TopConstraint;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};
use value_derive::{FromValue, ToValue};

/// 🤝️ What one wall join command does.
pub trait WallAction {
    fn run(&self, snapshot: &ModelSnapshot, ctx: &BimDispatchCtx) -> Result<Vec<ModelMutation>, Fault>;
}

pub fn handle<P: WallAction>(payload: &P, doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    payload.run(doc.snapshot, ctx).map(Emit::mutations)
}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "join-walls")]
pub struct JoinWalls {
    pub ids: Vec<String>,
}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "unjoin-walls")]
pub struct UnjoinWalls {
    pub ids: Vec<String>,
}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "attach-wall-bases")]
pub struct AttachWallBases {
    pub ids: Vec<String>,
    pub target: String,
}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "detach-walls")]
pub struct DetachWalls {
    pub ids: Vec<String>,
}

/// 🧱️ The shown walls among the explicit ids, else among the selection; refused when there is none.
fn walls(snapshot: &ModelSnapshot, ctx: &BimDispatchCtx, ids: &[String]) -> Result<Vec<String>, Fault> {
    let wanted = if ids.is_empty() { &ctx.selected } else { ids };
    let found: Vec<String> = visible(snapshot, ctx, wanted).into_iter().filter(|id| snapshot.walls.contains_key(id)).collect();
    if found.is_empty() {
        return Err(fault("bim.join.wall-missing", "no wall among the targets"));
    }
    Ok(found)
}

fn changed(mutations: Vec<ModelMutation>) -> Result<Vec<ModelMutation>, Fault> {
    if mutations.is_empty() {
        return Err(fault("bim.join.unchanged", "the walls are already like this"));
    }
    Ok(mutations)
}

/// 🔗️ One join field write per wall end whose preference differs from `wanted` (`auto` or `none`).
fn joined(snapshot: &ModelSnapshot, ids: &[String], wanted: &str) -> Vec<ModelMutation> {
    let Some(row) = kind_of("wall") else { return Vec::new() };
    ids.iter()
        .flat_map(|id| ["start_join", "end_join"].map(|key| (id, key)))
        .filter_map(|(id, key)| {
            let field = fields_of(row).find(|field| field.key == key)?;
            if (field.read)(snapshot, id).as_deref() == Some(wanted) {
                return None;
            }
            (field.write?)(snapshot, id, wanted)
        })
        .collect()
}

impl WallAction for JoinWalls {
    fn run(&self, snapshot: &ModelSnapshot, ctx: &BimDispatchCtx) -> Result<Vec<ModelMutation>, Fault> {
        changed(joined(snapshot, &walls(snapshot, ctx, &self.ids)?, "auto"))
    }
}

impl WallAction for UnjoinWalls {
    fn run(&self, snapshot: &ModelSnapshot, ctx: &BimDispatchCtx) -> Result<Vec<ModelMutation>, Fault> {
        changed(joined(snapshot, &walls(snapshot, ctx, &self.ids)?, "none"))
    }
}

impl WallAction for AttachWallBases {
    fn run(&self, snapshot: &ModelSnapshot, ctx: &BimDispatchCtx) -> Result<Vec<ModelMutation>, Fault> {
        let walls = walls(snapshot, ctx, &self.ids)?;
        let slab = Some(&self.target)
            .filter(|target| !target.is_empty())
            .or_else(|| self.ids.iter().chain(&ctx.selected).find(|id| snapshot.slabs.contains_key(id.as_str())))
            .filter(|target| snapshot.slabs.contains_key(target.as_str()))
            .ok_or_else(|| fault("bim.join.slab-missing", "no slab to stand the walls on"))?;
        changed(walls.iter().filter(|id| snapshot.walls.get(*id).is_some_and(|wall| wall.base_slab.as_ref() != Some(slab))).filter_map(|id| write_base_slab(snapshot, id, slab)).collect())
    }
}

impl WallAction for DetachWalls {
    fn run(&self, snapshot: &ModelSnapshot, ctx: &BimDispatchCtx) -> Result<Vec<ModelMutation>, Fault> {
        let mut mutations = Vec::new();
        for id in walls(snapshot, ctx, &self.ids)? {
            let Some(wall) = snapshot.walls.get(&id) else { continue };
            if matches!(wall.top, TopConstraint::Roof { .. } | TopConstraint::Slab { .. } | TopConstraint::Ceiling { .. }) {
                mutations.extend(write_top_attach(snapshot, &id, ""));
            }
            if wall.base_slab.is_some() {
                mutations.extend(write_base_slab(snapshot, &id, ""));
            }
        }
        changed(mutations)
    }
}
