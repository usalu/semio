//! 🗺️ Freezes the visible sheet projection for an active gesture.

use super::{Nest2dTransient, Nest2dTransientDiff};

/// 🗺️ Replaces the frozen stock identities and canvas fit.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "set-projection")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetProjection {
    pub projection_stock: Vec<String>,
    pub projection_copy: Vec<u32>,
    pub projection_fit: Vec<f64>,
    pub projection_offsets: Vec<f64>,
}

impl<Op> protocol::MutationKind<Nest2dTransient, Op> for SetProjection
where
    Op: protocol::Mutation<Nest2dTransient, Diff = Nest2dTransientDiff> + From<SetProjection>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "projection", kind: "set-projection", record: "SetProjection" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set Projection", "Projektion setzen")
    }
    fn target(&self) -> Vec<String> {
        vec!["projection".into()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest2dTransient, Op> for SetProjection
where
    Op: protocol::ColdMutation<Nest2dTransient, ReferenceDiff = Nest2dTransientDiff> + From<SetProjection>,
{
    fn diff(&self, base: &Nest2dTransient) -> protocol::MutationOutcome<Nest2dTransientDiff> {
        let diff = Nest2dTransientDiff {
            projection_stock: (base.projection_stock != self.projection_stock).then(|| self.projection_stock.clone()),
            projection_copy: (base.projection_copy != self.projection_copy).then(|| self.projection_copy.clone()),
            projection_fit: (base.projection_fit != self.projection_fit).then(|| self.projection_fit.clone()),
            projection_offsets: (base.projection_offsets != self.projection_offsets).then(|| self.projection_offsets.clone()),
            ..Nest2dTransientDiff::default()
        };
        if protocol::DiffAlgebra::<Nest2dTransient>::is_empty(&diff) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The mutation changes nothing. / Die Mutation ändert nichts.");
        }
        protocol::MutationOutcome::new(diff)
    }
    fn inverse(&self, base: &Nest2dTransient) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(vec![Op::from(SetProjection { projection_stock: base.projection_stock.clone(), projection_copy: base.projection_copy.clone(), projection_fit: base.projection_fit.clone(), projection_offsets: base.projection_offsets.clone() })])
    }
}
