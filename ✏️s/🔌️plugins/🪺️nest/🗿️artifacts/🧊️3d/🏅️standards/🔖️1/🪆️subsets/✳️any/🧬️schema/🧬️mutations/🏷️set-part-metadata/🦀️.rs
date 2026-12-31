//! 🏷️ Guarded part metadata without geometry.
use crate::diff::{Nest3dDiff, Nest3dPartPatch, Nest3dPartsModification};
use crate::schema::snapshot::{Nest3dSnapshot, PartMetadata3d};
use crate::schema::mutations::{invalid, missing, no_op, outcome};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🏷️ Changes metadata only while the observed metadata still matches.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetPartMetadata { pub id: String, pub expected: PartMetadata3d, pub metadata: PartMetadata3d }

impl SetPartMetadata {
    fn inverse_leaf(&self) -> Self { Self { id: self.id.clone(), expected: self.metadata.clone(), metadata: self.expected.clone() } }
    fn admit<Op>(&self) -> Result<(), String>
    where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<SetPartMetadata> {
        let operations: Vec<Op> = vec![self.clone().into(), self.inverse_leaf().into()];
        semio_os_store_one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<Nest3dSnapshot, Op>(operations.iter()).map(|_| ()).map_err(|error| error.to_string())
    }
}
impl<Op> MutationKind<Nest3dSnapshot, Op> for SetPartMetadata
where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<SetPartMetadata> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "part-metadata", kind: "set-part-metadata", record: "SetPartMetadata" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Set part metadata", "Teilmetadaten ändern") }
    fn target(&self) -> Vec<String> { vec![self.id.clone()] }
}
impl<Op> protocol::ColdMutationKind<Nest3dSnapshot, Op> for SetPartMetadata
where Op: protocol::ColdMutation<Nest3dSnapshot, ReferenceDiff = Nest3dDiff> + protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<SetPartMetadata> {
    fn diff(&self, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
        let Some(old) = base.part(&self.id) else { return missing("part", &self.id) };
        if old.metadata() != self.expected { return invalid("part metadata changed".into(), &self.id); }
        if let Err(reason) = self.metadata.validate() { return invalid(reason, &self.id); }
        if self.expected == self.metadata { return no_op("Part metadata is unchanged.".into()); }
        if let Err(reason) = self.admit::<Op>() { return invalid(format!("metadata edit cannot be recorded: {reason}"), &self.id); }
        let mut delta = Nest3dDiff::default();
        delta.parts.modified.push(Nest3dPartsModification { id: self.id.clone(), patch: Nest3dPartPatch { metadata: Some(self.metadata.clone()), ..Default::default() } });
        outcome(delta)
    }
    fn inverse(&self, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if base.part(&self.id).is_none_or(|old| old.metadata() != self.expected) || self.expected == self.metadata || self.metadata.validate().is_err() || self.admit::<Op>().is_err() { return Ok(Vec::new()); }
        Ok(vec![self.inverse_leaf().into()])
    }
}
