//! 🪟️ One atomic replacement of a surface polygon and its authored aperture polygons.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};
use crate::{diff::ReferenceEnergyModelDiff, snapshot::reference::EnergyModelSnapshot};

/// 🪟️ The new authored ring of one aperture; an empty ring preserves derived geometry.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::NativeReceive, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct CompoundApertureVertices {
    pub id: crate::model::EntityId,
    pub new_vertices_m: Vec<[f64; 3]>,
}

/// 🧱️ Replaces a host polygon and its aperture rings as one geometry operation.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::NativeReceive, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "replace-surface-with-apertures")]
pub struct ReplaceSurfaceWithApertures {
    pub id: crate::model::EntityId,
    pub new_vertices_m: Vec<[f64; 3]>,
    pub apertures: semio_framework_value_persistent::list::PagedList<CompoundApertureVertices, {usize::MAX}>,
}

impl semio_s_artifact_energy_model_native_mutations_lifecycle::plane::CompoundGeometryInput for ReplaceSurfaceWithApertures {
    fn host_id(&self) -> u32 { self.id.0 }
    fn host_vertices(&self) -> &Vec<[f64; 3]> { &self.new_vertices_m }
    fn aperture_count(&self) -> usize { self.apertures.len() }
    fn aperture_work(&self, index: usize) -> Result<u64, semio_framework_value::ValueError> { self.apertures.get_source_work_demand(index).map_err(|_| semio_framework_value::ValueError::invariant("compound aperture rank is invalid")) }
    fn aperture_id(&self, index: usize) -> u32 { self.apertures[index].id.0 }
    fn aperture_vertices(&self, index: usize) -> &Vec<[f64; 3]> { &self.apertures[index].new_vertices_m }
}

impl<Op> protocol::MutationKind<EnergyModelSnapshot, Op> for ReplaceSurfaceWithApertures
where Op: protocol::Mutation<EnergyModelSnapshot, Diff = ReferenceEnergyModelDiff> + From<Self> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "replace", entity: "surface", kind: "replace-surface-with-apertures", record: "ReplacedSurfaceWithApertures" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native(&format!("Replace surface {} and its aperture polygons", self.id.0), &format!("Oberfläche {} und ihre Öffnungspolygone ersetzen", self.id.0)) }
    fn target(&self) -> Vec<String> { vec![self.id.0.to_string()] }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[path = "🧳️native/↩️inverse/🦀️.rs"]
mod inverse_owner;

#[path = "🧳️native/🦀️.rs"]
mod native;
