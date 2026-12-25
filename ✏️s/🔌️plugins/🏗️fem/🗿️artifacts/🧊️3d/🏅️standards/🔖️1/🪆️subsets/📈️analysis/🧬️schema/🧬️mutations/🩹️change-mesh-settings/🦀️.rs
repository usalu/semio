//! 🕸️ Sparse durable mesh settings intent.
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::{snapshot::{Fem3dSnapshot, Fem3dSnapshotValue}, structure::{FemElementOrder, FemSingularityMode, FemMeshSettings}};
use semio_s_artifact_fem_3d_diff::standards::v1::subsets::any::schema::diff::Fem3dDiff;
use semio_framework_value_derive::{FromValue, ToValue};
use protocol::{MutationKind, SemanticDescriptor};
/// 🪨️ Singularities settings authored by one event.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Fem3dMeshSingularityPatch {
    #[value(skip_serializing_if = "Option::is_none")]
    pub mode: Option<FemSingularityMode>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub corner_angle: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub size_ratio: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub point_loads: Option<bool>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub point_supports: Option<bool>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    pub clear_radius: bool,
}
/// 🔁️ Adaptive settings authored by one event.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Fem3dMeshAdaptivePatch {
    #[value(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub target_error: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub max_iterations: Option<u32>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub singular_reach: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub pass_growth: Option<f64>,
}
/// 🕸️ Global mesh settings authored by one event.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Fem3dMeshSettingsPatch {
    #[value(skip_serializing_if = "Option::is_none")]
    pub order: Option<FemElementOrder>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub min_size: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub max_size: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub growth_rate: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub min_angle: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub max_elements: Option<usize>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub smoothing_iterations: Option<u32>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    pub clear_size: bool,
    #[value(skip_serializing_if = "Option::is_none")]
    pub singularities: Option<Fem3dMeshSingularityPatch>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub adaptive: Option<Fem3dMeshAdaptivePatch>,
}
/// 🩹️ Changes only supplied mesh settings.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "change-mesh-settings")]
pub struct ChangeMeshSettings { pub patch: Fem3dMeshSettingsPatch }
impl<Op> MutationKind<Fem3dSnapshot, Op> for ChangeMeshSettings where Op: protocol::Mutation<Fem3dSnapshot, Diff = Fem3dDiff> + From<ChangeMeshSettings> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "mesh-settings", kind: "change-mesh-settings", record: "ChangedMeshSettings" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Change mesh settings", "Netzeinstellungen ändern") }
    fn target(&self) -> Vec<String> { Vec::new() }
}
impl Fem3dMeshSettingsPatch {
    /// 🎯️ The settings `before` becomes under the supplied fields, or why the result is refused.
    pub fn candidate(&self, before: &FemMeshSettings) -> Result<FemMeshSettings, String> {
        let p = self;
        if p.clear_size && p.size.is_some() || p.singularities.as_ref().is_some_and(|s| s.clear_radius && s.radius.is_some()) {
            return Err("Conflicting mesh settings fields.".into());
        }
        let mut mesh = before.clone();
        if let Some(value) = p.order { mesh.order = value; }
        if let Some(value) = p.min_size { mesh.min_size = value; }
        if let Some(value) = p.max_size { mesh.max_size = value; }
        if let Some(value) = p.growth_rate { mesh.growth_rate = value; }
        if let Some(value) = p.min_angle { mesh.min_angle = value; }
        if let Some(value) = p.max_elements { mesh.max_elements = value; }
        if let Some(value) = p.smoothing_iterations { mesh.smoothing_iterations = value; }
        if p.clear_size { mesh.size = None; } else if let Some(value) = p.size { mesh.size = Some(value); }
        if let Some(s) = &p.singularities {
        if let Some(value) = s.mode { mesh.singularities.mode = value; }
        if let Some(value) = s.corner_angle { mesh.singularities.corner_angle = value; }
        if let Some(value) = s.size_ratio { mesh.singularities.size_ratio = value; }
        if let Some(value) = s.point_loads { mesh.singularities.point_loads = value; }
        if let Some(value) = s.point_supports { mesh.singularities.point_supports = value; }
            if s.clear_radius { mesh.singularities.radius = None; } else if let Some(value) = s.radius { mesh.singularities.radius = Some(value); }
        }
        if let Some(a) = &p.adaptive {
        if let Some(value) = a.enabled { mesh.adaptive.enabled = value; }
        if let Some(value) = a.target_error { mesh.adaptive.target_error = value; }
        if let Some(value) = a.max_iterations { mesh.adaptive.max_iterations = value; }
        if let Some(value) = a.singular_reach { mesh.adaptive.singular_reach = value; }
        if let Some(value) = a.pass_growth { mesh.adaptive.pass_growth = value; }
        }
        match mesh.violation() { Some(message) => Err(message), None => Ok(mesh) }
    }
}
impl ChangeMeshSettings {
    fn diff(&self, base: &Fem3dSnapshotValue) -> protocol::MutationOutcome<Fem3dDiff> {
        let before = base.mesh.clone().unwrap_or_default();
        let mesh = match self.patch.candidate(&before) {
            Ok(mesh) => mesh,
            Err(message) => return protocol::MutationOutcome::fatal("mutation.invariant", message, Vec::<String>::new()),
        };
        if let Some(breach) = semio_s_artifact_fem_3d_guards::standards::v1::subsets::any::schema::guards::mesh_breach(&mesh, base) { return protocol::MutationOutcome::fatal("mutation.invariant", breach, Vec::<String>::new()); }
        if mesh == before { return protocol::MutationOutcome::empty().warning("mutation.no-op", "Mesh settings are unchanged."); }
        protocol::MutationOutcome::new(Fem3dDiff { mesh: Some(mesh), ..Default::default() })
    }
}
impl<Op> protocol::ColdMutationKind<Fem3dSnapshotValue, Op> for ChangeMeshSettings where Op: protocol::ColdMutation<Fem3dSnapshotValue, ReferenceDiff = Fem3dDiff> + From<ChangeMeshSettings> {
    fn diff(&self, base: &Fem3dSnapshotValue) -> protocol::MutationOutcome<Fem3dDiff> { self.diff(base) }
    fn inverse(&self, base: &Fem3dSnapshotValue) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if self.diff(base).diff().mesh.is_none() { return Ok(Vec::new()); }
        let mesh: FemMeshSettings = base.mesh.clone().unwrap_or_default();
        let p = &self.patch;
        let patch = Fem3dMeshSettingsPatch {
            order: p.order.map(|_| mesh.order),
            min_size: p.min_size.map(|_| mesh.min_size),
            max_size: p.max_size.map(|_| mesh.max_size),
            growth_rate: p.growth_rate.map(|_| mesh.growth_rate),
            min_angle: p.min_angle.map(|_| mesh.min_angle),
            max_elements: p.max_elements.map(|_| mesh.max_elements),
            smoothing_iterations: p.smoothing_iterations.map(|_| mesh.smoothing_iterations),
            size: if p.size.is_some() || p.clear_size { mesh.size } else { None },
            clear_size: (p.size.is_some() || p.clear_size) && mesh.size.is_none(),
            singularities: p.singularities.as_ref().map(|s| Fem3dMeshSingularityPatch {
            mode: s.mode.map(|_| mesh.singularities.mode),
            corner_angle: s.corner_angle.map(|_| mesh.singularities.corner_angle),
            size_ratio: s.size_ratio.map(|_| mesh.singularities.size_ratio),
            point_loads: s.point_loads.map(|_| mesh.singularities.point_loads),
            point_supports: s.point_supports.map(|_| mesh.singularities.point_supports),
                radius: if s.radius.is_some() || s.clear_radius { mesh.singularities.radius } else { None },
                clear_radius: (s.radius.is_some() || s.clear_radius) && mesh.singularities.radius.is_none(),
            }),
            adaptive: p.adaptive.as_ref().map(|a| Fem3dMeshAdaptivePatch {
            enabled: a.enabled.map(|_| mesh.adaptive.enabled),
            target_error: a.target_error.map(|_| mesh.adaptive.target_error),
            max_iterations: a.max_iterations.map(|_| mesh.adaptive.max_iterations),
            singular_reach: a.singular_reach.map(|_| mesh.adaptive.singular_reach),
            pass_growth: a.pass_growth.map(|_| mesh.adaptive.pass_growth),
            }),
        };
        Ok(vec![Op::from(ChangeMeshSettings { patch })])
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
