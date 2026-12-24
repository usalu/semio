//! 🌱️ The first authoring step on a model that lacks its containers: a site, a building, a ground floor with its plan view and the type a tool draws with, as the mutations that go in front of that step in the same edit, so that one undo removes all of it.

use semio_s_artifact_bim_model_entities::editor::bim::entities::{id_taken, kind_of};
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::{apply_model_mutation_owned, ModelMutation};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;

/// 🧭️ How deep the containers must reach for the step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Need {
    Nothing,
    Site,
    Building,
    Storey,
}

/// 🌱️ The model as it is after the missing records exist, and the mutations that bring them.
pub struct Starter {
    pub model: ModelSnapshot,
    pub mutations: Vec<ModelMutation>,
}

struct Seed {
    model: ModelSnapshot,
    mutations: Vec<ModelMutation>,
}

impl Seed {
    fn add(&mut self, kind: &str, base: &str, parent: &str, name: &str) -> Result<String, &'static str> {
        let create = kind_of(kind).and_then(|row| row.create).ok_or("bim.create.unsupported")?;
        let id = std::iter::once(base.to_string()).chain((2..).map(|ordinal| format!("{base}-{ordinal}"))).find(|id| !id_taken(&self.model, id)).unwrap_or_else(|| base.to_string());
        let mutation = create(&self.model, &id, parent, name)?;
        self.model = apply_model_mutation_owned(std::mem::take(&mut self.model), &mutation).map_err(|_| "bim.tool.rejected")?;
        self.mutations.push(mutation);
        Ok(id)
    }
}

/// 🔎️ Whether `snapshot` lacks a container of `need` or any type of the entity kind `family`, without building anything.
pub fn lacks(snapshot: &ModelSnapshot, need: Need, family: Option<&str>) -> bool {
    let container = match need {
        Need::Nothing => false,
        Need::Site => snapshot.sites.is_empty(),
        Need::Building => snapshot.buildings.is_empty(),
        Need::Storey => snapshot.storeys.is_empty(),
    };
    container || family.and_then(kind_of).is_some_and(|row| row.create.is_some() && (row.ids)(snapshot).is_empty())
}

/// 🌱️ What the step needs before it can write, or nothing when the model already holds it. Names are in the viewer's language.
pub fn starter(snapshot: &ModelSnapshot, need: Need, family: Option<&str>, labels: Option<&'static BimLabels>) -> Result<Option<Starter>, &'static str> {
    if !lacks(snapshot, need, family) {
        return Ok(None);
    }
    let labels = labels.unwrap_or(&BimLabels::NATIVE_EN);
    let mut seed = Seed { model: snapshot.clone(), mutations: Vec::new() };
    if need >= Need::Site && seed.model.sites.is_empty() {
        seed.add("site", "site", "", labels.kind_site.as_str())?;
    }
    if need >= Need::Building && seed.model.buildings.is_empty() {
        seed.add("building", "building", "", labels.kind_building.as_str())?;
    }
    if need >= Need::Storey && seed.model.storeys.is_empty() {
        let storey = seed.add("storey", "storey-ground", "", labels.name_ground_floor.as_str())?;
        let title = BimLabels::named(labels.view_plan_of, labels.name_ground_floor.as_str());
        seed.add("view", "view-ground", &storey, &title)?;
    }
    if let Some(row) = family.and_then(kind_of).filter(|row| row.create.is_some() && (row.ids)(&seed.model).is_empty()) {
        if seed.model.materials.is_empty() {
            seed.add("material", "material-default", "", labels.kind_material.as_str())?;
        }
        seed.add(row.kind, &format!("{}-default", row.kind), "", (row.label)(labels).as_str())?;
    }
    Ok(Some(Starter { model: seed.model, mutations: seed.mutations }))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
