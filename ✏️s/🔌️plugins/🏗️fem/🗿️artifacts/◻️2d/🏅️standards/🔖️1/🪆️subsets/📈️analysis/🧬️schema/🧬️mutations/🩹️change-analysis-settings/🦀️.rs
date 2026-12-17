//! 🎛️ Updates only the analysis settings named by the author.

use protocol::{ColdMutationKind, MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_fem_2d_diff::standards::v1::subsets::any::schema::diff::{Fem2dAnalysisPatch, Fem2dDiff};
use semio_s_artifact_fem_2d_guards::standards::v1::subsets::any::schema::guards::analysis_bounds;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::{Fem2dSnapshot, Fem2dSnapshotValue};

/// 🩹️ An analysis change has no mesh fields and owns only supplied analysis fields.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "change-analysis-settings")]
pub struct ChangeAnalysisSettings {
    #[dsl(block)]
    pub patch: Fem2dAnalysisPatch,
}

impl<Op> MutationKind<Fem2dSnapshot, Op> for ChangeAnalysisSettings
where
    Op: protocol::Mutation<Fem2dSnapshot, Diff = Fem2dDiff> + From<Self>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "analysis-settings", kind: "change-analysis-settings", record: "ChangedAnalysisSettings" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change analysis settings", "Analyseeinstellungen ändern")
    }
    fn target(&self) -> Vec<String> { Vec::new() }
}

impl<Op> ColdMutationKind<Fem2dSnapshotValue, Op> for ChangeAnalysisSettings
where
    Op: protocol::ColdMutation<Fem2dSnapshotValue, ReferenceDiff = Fem2dDiff> + From<Self>,
{
    fn diff(&self, base: &Fem2dSnapshotValue) -> protocol::MutationOutcome<Fem2dDiff> {
        let candidate = self.patch.applied(&base.analysis);
        if let Some(rejection) = analysis_bounds(&candidate) { return rejection; }
        if candidate == base.analysis {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The analysis settings are unchanged.");
        }
        protocol::MutationOutcome::new(Fem2dDiff { analysis: Some(self.patch.clone()), ..Default::default() })
    }

    fn inverse(&self, base: &Fem2dSnapshotValue) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if <Self as ColdMutationKind<Fem2dSnapshotValue, Op>>::diff(self, base).diff().analysis.is_none() {
            return Ok(Vec::new());
        }
        Ok(vec![Op::from(Self { patch: self.patch.inverse_against(&base.analysis) })])
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
