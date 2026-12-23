//! 🏁️ Replaces the app-local solve result every WFC 2D window paints from.

use super::{Wfc2dTransient, Wfc2dTransientDiff, Wfc2dTransientMutation};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "set-solve")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetSolve {
    pub cells: String,
    pub contradiction: bool,
    pub source_revision: Vec<u8>,
}

impl<Op> protocol::MutationKind<Wfc2dTransient, Op> for SetSolve
where
    Op: protocol::Mutation<Wfc2dTransient, Diff = Wfc2dTransientDiff> + From<SetSolve>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "solve", kind: "set-solve", record: "SetSolve" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set Solve", "Lösung setzen")
    }
    fn target(&self) -> Vec<String> {
        vec!["cells".into()]
    }
}

impl<Op> protocol::ColdMutationKind<Wfc2dTransient, Op> for SetSolve
where
    Op: protocol::ColdMutation<Wfc2dTransient, ReferenceDiff = Wfc2dTransientDiff> + From<SetSolve>,
{
    fn diff(&self, base: &Wfc2dTransient) -> protocol::MutationOutcome<Wfc2dTransientDiff> {
        let diff = Wfc2dTransientDiff { cells: (base.cells != self.cells).then(|| self.cells.clone()), contradiction: (base.contradiction != self.contradiction).then_some(self.contradiction), source_revision: (base.source_revision != self.source_revision).then(|| self.source_revision.clone()) };
        if protocol::DiffAlgebra::<Wfc2dTransient>::is_empty(&diff) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The solve already holds that result.");
        }
        protocol::MutationOutcome::new(diff)
    }
    fn inverse(&self, base: &Wfc2dTransient) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok((|| {
        vec![Self { cells: base.cells.clone(), contradiction: base.contradiction, source_revision: base.source_revision.clone() }.into()]
    
    })())
}
}

protocol::retained_set_record!(SetSolve => Wfc2dTransient, Wfc2dTransientDiff, Wfc2dTransientMutation { authored: SetSolve = |leaf| leaf, source_work: 1, patch: |value: SetSolve| (Wfc2dTransientDiff { cells: Some(value.cells), contradiction: Some(value.contradiction), source_revision: Some(value.source_revision) },3), patch_work: || Ok(3), inverse: |root: Wfc2dTransient| (SetSolve { cells: root.cells, contradiction: root.contradiction, source_revision: root.source_revision }.into(),4), inverse_work: || Ok(4) });
