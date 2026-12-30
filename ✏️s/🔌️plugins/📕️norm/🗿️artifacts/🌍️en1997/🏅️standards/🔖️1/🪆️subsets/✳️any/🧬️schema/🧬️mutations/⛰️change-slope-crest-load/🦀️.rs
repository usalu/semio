//! ⛰️ `change-slope-crest-load` mutation leaf: replaces `crest_load` of one slope; an empty value clears the entry.

use semio_s_artifact_norm_en1997_diff::{En1997Diff, En1997SlopesPatch, En1997SlopesRows};
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ChangeSlopeCrestLoad {
    pub id: String,
    #[value(required)]
    #[cfg_attr(any(test, feature = "test-support"), serde(deserialize_with = "serde::Deserialize::deserialize"))]
    pub crest_load: Option<f64>,
}

impl<Op> protocol::MutationKind<En1997Snapshot, Op> for ChangeSlopeCrestLoad where Op: protocol::Mutation<En1997Snapshot, Diff = En1997Diff> + From<Self> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "slope-crest-load", kind: "change-slope-crest-load", record: "ChangeSlopeCrestLoad" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change crest load of the slope", "Auflast auf der Böschungskrone ändern")
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<En1997Snapshot, Op> for ChangeSlopeCrestLoad where Op: protocol::ColdMutation<En1997Snapshot, ReferenceDiff = En1997Diff> + From<Self> {
    fn diff(&self, base: &En1997Snapshot) -> protocol::MutationOutcome<En1997Diff> {
        if [self.crest_load].into_iter().flatten().any(|value| !value.is_finite()) {
            return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be finite.", Vec::<String>::new());
        }
        let Some(row) = base.slopes.iter().find(|row| row.id == self.id) else {
            return protocol::MutationOutcome::error("mutation.target-missing", "Slope missing.", vec![self.id.clone()]);
        };
        if row.crest_load == self.crest_load {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The slope already has these values.");
        }
        let patch = En1997SlopesPatch {
            crest_load: (row.crest_load != self.crest_load).then_some(self.crest_load).flatten(),
            clear_crest_load: (row.crest_load != self.crest_load && self.crest_load.is_none()).then_some(true),
            ..Default::default()
        };
        protocol::MutationOutcome::new(En1997Diff { slopes: Some(En1997SlopesRows::modification(&self.id, patch)), ..Default::default() })
    }
    fn inverse(&self, base: &En1997Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(base.slopes.iter().find(|row| row.id == self.id).map(|row| vec![Op::from(Self { id: self.id.clone(), crest_load: row.crest_load })]).unwrap_or_default())
    }
}
