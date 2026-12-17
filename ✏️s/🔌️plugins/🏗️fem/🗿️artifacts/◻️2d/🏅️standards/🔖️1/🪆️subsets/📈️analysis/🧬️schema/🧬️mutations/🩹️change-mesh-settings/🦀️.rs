//! 🕸️ Changes global mesh controls without authoring local size or analysis data.

use protocol::{ColdMutationKind, MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_fem_2d_diff::standards::v1::subsets::any::schema::diff::Fem2dDiff;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::{Fem2dSnapshot, Fem2dSnapshotValue};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemElementOrder, FemMeshSettings, FemSingularityMode};

/// 🌀️ Individual parameters controlling singularity detection and refinement.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Fem2dMeshSingularityPatch {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<FemSingularityMode>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub corner_angle: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub size_ratio: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub point_loads: Option<bool>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub point_supports: Option<bool>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    #[value(default, skip_serializing_if = "std::ops::Not::not")]
    pub clear_radius: bool,
}

/// 🔬️ Individual controls of adaptive refinement.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Fem2dMeshAdaptivePatch {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub target_error: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max_iterations: Option<u32>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub singular_reach: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub pass_growth: Option<f64>,
}

/// 🛠️ Global mesh fields authored by one command.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Fem2dMeshSettingsPatch {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<FemElementOrder>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub min_size: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max_size: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub growth_rate: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub min_angle: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max_elements: Option<usize>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub smoothing_iterations: Option<u32>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    #[value(default, skip_serializing_if = "std::ops::Not::not")]
    pub clear_size: bool,
    #[dsl(block)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub singularities: Option<Fem2dMeshSingularityPatch>,
    #[dsl(block)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub adaptive: Option<Fem2dMeshAdaptivePatch>,
}

impl Fem2dMeshSettingsPatch {
    /// 🎯️ Applies the supplied controls and validates them against the live settings.
    pub fn candidate(&self, before: &FemMeshSettings) -> Result<FemMeshSettings, String> {
        if self.size.is_some() && self.clear_size || self.singularities.as_ref().is_some_and(|patch| patch.radius.is_some() && patch.clear_radius) {
            return Err("A mesh settings patch cannot both clear and set a value.".into());
        }
        if self.max_elements.is_some_and(|count| u32::try_from(count).is_err()) {
            return Err("The mesh element budget must fit an unsigned 32-bit value.".into());
        }
        let mut next = before.clone();
        next.order = self.order.unwrap_or(before.order);
        next.min_size = self.min_size.unwrap_or(before.min_size);
        next.max_size = self.max_size.unwrap_or(before.max_size);
        next.growth_rate = self.growth_rate.unwrap_or(before.growth_rate);
        next.min_angle = self.min_angle.unwrap_or(before.min_angle);
        next.max_elements = self.max_elements.unwrap_or(before.max_elements);
        next.smoothing_iterations = self.smoothing_iterations.unwrap_or(before.smoothing_iterations);
        next.size = if self.clear_size { None } else { self.size.or(before.size) };
        if let Some(patch) = &self.singularities {
            next.singularities.mode = patch.mode.unwrap_or(before.singularities.mode);
            next.singularities.corner_angle = patch.corner_angle.unwrap_or(before.singularities.corner_angle);
            next.singularities.size_ratio = patch.size_ratio.unwrap_or(before.singularities.size_ratio);
            next.singularities.point_loads = patch.point_loads.unwrap_or(before.singularities.point_loads);
            next.singularities.point_supports = patch.point_supports.unwrap_or(before.singularities.point_supports);
            next.singularities.radius = if patch.clear_radius { None } else { patch.radius.or(before.singularities.radius) };
        }
        if let Some(patch) = &self.adaptive {
            next.adaptive.enabled = patch.enabled.unwrap_or(before.adaptive.enabled);
            next.adaptive.target_error = patch.target_error.unwrap_or(before.adaptive.target_error);
            next.adaptive.max_iterations = patch.max_iterations.unwrap_or(before.adaptive.max_iterations);
            next.adaptive.singular_reach = patch.singular_reach.unwrap_or(before.adaptive.singular_reach);
            next.adaptive.pass_growth = patch.pass_growth.unwrap_or(before.adaptive.pass_growth);
        }
        match next.violation() { Some(message) => Err(message), None => Ok(next) }
    }

    fn inverse_against(&self, before: &FemMeshSettings) -> Self {
        let changes_size = self.size.is_some() || self.clear_size;
        Self {
            order: self.order.map(|_| before.order),
            min_size: self.min_size.map(|_| before.min_size),
            max_size: self.max_size.map(|_| before.max_size),
            growth_rate: self.growth_rate.map(|_| before.growth_rate),
            min_angle: self.min_angle.map(|_| before.min_angle),
            max_elements: self.max_elements.map(|_| before.max_elements),
            smoothing_iterations: self.smoothing_iterations.map(|_| before.smoothing_iterations),
            size: changes_size.then_some(before.size).flatten(),
            clear_size: changes_size && before.size.is_none(),
            singularities: self.singularities.as_ref().map(|patch| {
                let changes_radius = patch.radius.is_some() || patch.clear_radius;
                Fem2dMeshSingularityPatch {
                    mode: patch.mode.map(|_| before.singularities.mode),
                    corner_angle: patch.corner_angle.map(|_| before.singularities.corner_angle),
                    size_ratio: patch.size_ratio.map(|_| before.singularities.size_ratio),
                    point_loads: patch.point_loads.map(|_| before.singularities.point_loads),
                    point_supports: patch.point_supports.map(|_| before.singularities.point_supports),
                    radius: changes_radius.then_some(before.singularities.radius).flatten(),
                    clear_radius: changes_radius && before.singularities.radius.is_none(),
                }
            }),
            adaptive: self.adaptive.as_ref().map(|patch| Fem2dMeshAdaptivePatch {
                enabled: patch.enabled.map(|_| before.adaptive.enabled),
                target_error: patch.target_error.map(|_| before.adaptive.target_error),
                max_iterations: patch.max_iterations.map(|_| before.adaptive.max_iterations),
                singular_reach: patch.singular_reach.map(|_| before.adaptive.singular_reach),
                pass_growth: patch.pass_growth.map(|_| before.adaptive.pass_growth),
            }),
        }
    }
}

/// 🩹️ A mesh settings event owns only the fields supplied in its patch.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "change-mesh-settings")]
pub struct ChangeMeshSettings {
    #[dsl(block)]
    pub patch: Fem2dMeshSettingsPatch,
}

impl<Op> MutationKind<Fem2dSnapshot, Op> for ChangeMeshSettings where Op: protocol::Mutation<Fem2dSnapshot, Diff = Fem2dDiff> + From<Self> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "mesh-settings", kind: "change-mesh-settings", record: "ChangedMeshSettings" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Change mesh settings", "Netzeinstellungen ändern") }
    fn target(&self) -> Vec<String> { Vec::new() }
}

impl<Op> ColdMutationKind<Fem2dSnapshotValue, Op> for ChangeMeshSettings where Op: protocol::ColdMutation<Fem2dSnapshotValue, ReferenceDiff = Fem2dDiff> + From<Self> {
    fn diff(&self, base: &Fem2dSnapshotValue) -> protocol::MutationOutcome<Fem2dDiff> {
        let defaults = FemMeshSettings::default();
        let before = base.mesh.as_ref().unwrap_or(&defaults);
        match self.patch.candidate(before) {
            Ok(candidate) if &candidate != before => protocol::MutationOutcome::new(Fem2dDiff { mesh: Some(candidate), ..Default::default() }),
            Ok(_) => protocol::MutationOutcome::empty().warning("mutation.no-op", "The mesh settings are unchanged."),
            Err(message) => protocol::MutationOutcome::fatal("mutation.invariant", message, Vec::<String>::new()),
        }
    }

    fn inverse(&self, base: &Fem2dSnapshotValue) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if <Self as ColdMutationKind<Fem2dSnapshotValue, Op>>::diff(self, base).diff().mesh.is_none() {
            return Ok(Vec::new());
        }
        let defaults = FemMeshSettings::default();
        let before = base.mesh.as_ref().unwrap_or(&defaults);
        Ok(vec![Op::from(Self { patch: self.patch.inverse_against(before) })])
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
