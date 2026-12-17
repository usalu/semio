//! 🩹️ Sparse durable analysis settings intent.
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::{Fem3dSnapshot, Fem3dSnapshotValue};
use semio_s_artifact_fem_3d_diff::standards::v1::subsets::any::schema::diff::{Fem3dAnalysisPatch, Fem3dDiff};
use semio_framework_value_derive::{FromValue, ToValue};
use protocol::{MutationKind, SemanticDescriptor};

/// ⚙️ Changes only the supplied analysis settings.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "change-analysis-settings")]
pub struct ChangeAnalysisSettings { pub patch: Fem3dAnalysisPatch }
impl<Op> MutationKind<Fem3dSnapshot, Op> for ChangeAnalysisSettings where Op: protocol::Mutation<Fem3dSnapshot, Diff = Fem3dDiff> + From<ChangeAnalysisSettings> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "analysis-settings", kind: "change-analysis-settings", record: "ChangedAnalysisSettings" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Change analysis settings", "Analyseeinstellungen ändern") }
    fn target(&self) -> Vec<String> { Vec::new() }
}
impl ChangeAnalysisSettings {
    fn diff(&self, base: &Fem3dSnapshotValue) -> protocol::MutationOutcome<Fem3dDiff> {
        let settings = self.patch.applied(&base.analysis);
        if let Some(breach) = semio_s_artifact_fem_3d_guards::standards::v1::subsets::any::schema::guards::analysis_breach(&settings) {
            return protocol::MutationOutcome::fatal("mutation.invariant", breach, Vec::<String>::new());
        }
        if settings == base.analysis { return protocol::MutationOutcome::empty().warning("mutation.no-op", "Analysis settings are unchanged."); }
        protocol::MutationOutcome::new(Fem3dDiff { analysis: Some(self.patch.clone()), ..Default::default() })
    }
}
impl<Op> protocol::ColdMutationKind<Fem3dSnapshotValue, Op> for ChangeAnalysisSettings where Op: protocol::ColdMutation<Fem3dSnapshotValue, ReferenceDiff = Fem3dDiff> + From<ChangeAnalysisSettings> {
    fn diff(&self, base: &Fem3dSnapshotValue) -> protocol::MutationOutcome<Fem3dDiff> { self.diff(base) }
    fn inverse(&self, base: &Fem3dSnapshotValue) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if self.diff(base).diff().analysis.is_none() { return Ok(Vec::new()); }
        Ok(vec![Op::from(ChangeAnalysisSettings { patch: self.patch.inverse_against(&base.analysis) })])
    }
}
