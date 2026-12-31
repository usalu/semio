//! 🧩️ Creates an owner and its guarded placements atomically.
use crate::diff::{Nest3dDiff, Nest3dPlacementsDelta, Nest3dReservationsDelta, Nest3dPartsDelta};
use crate::schema::snapshot::{Nest3dSnapshot, Placement3d, PlacementKey, Part3d};
use crate::schema::mutations::{duplicate, invalid, outcome, sort_placements};
use crate::schema::mutations::delete_part::DeletePart;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🧩️ Creates one owner with its initial placements.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct CreatePart { pub part: Part3d, pub placements: Vec<Placement3d>, pub reservations: Vec<PlacementKey>, pub counterpart_sources: Vec<String> }
impl CreatePart {
    fn plan(&self, base: &Nest3dSnapshot) -> Result<(Vec<Placement3d>, Vec<PlacementKey>, DeletePart), String> {
        if base.part(&self.part.id).is_some() { return Err("target already exists".into()); }
        self.part.validate()?;
        if crate::schema::snapshot::container_sources(base, &self.placements).as_deref() != Some(self.counterpart_sources.as_slice()) { return Err("counterpart owner changed".into()); }
        let mut keys: std::collections::BTreeSet<_> = base.placements.iter().map(Placement3d::placement_key).collect();
        for row in &self.placements {
            if row.part_id != self.part.id || row.copy >= self.part.quantity || !base.container(&row.container_id).is_some_and(|target| row.container_copy < target.quantity) || !keys.insert(row.placement_key()) { return Err("restored placement is unavailable".into()); }
            row.pose.validate()?;
        }
        keys.extend(base.waiting_reservations.iter().cloned());
        for key in &self.reservations { if key.part_id != self.part.id || key.copy >= self.part.quantity || !keys.insert(key.clone()) { return Err("restored reservation is unavailable".into()); } }
        let mut expected_reservations = self.reservations.clone(); expected_reservations.sort();
        let mut reservations = base.waiting_reservations.clone(); reservations.extend(expected_reservations.iter().cloned()); reservations.sort();
        let mut expected = self.placements.clone();
        sort_placements(&mut expected);
        let mut rows = base.placements.clone();
        rows.extend(expected.iter().cloned());
        sort_placements(&mut rows);
        Ok((rows, reservations, DeletePart { id: self.part.id.clone(), expected: Some(self.part.clone()), expected_placements: Some(expected), expected_reservations: Some(expected_reservations) }))
    }
    fn admit<Op>(&self, inverse: DeletePart) -> Result<(), String>
    where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<CreatePart> + From<DeletePart> {
        let operations: Vec<Op> = vec![self.clone().into(), inverse.into()];
        semio_os_store_one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<Nest3dSnapshot, Op>(operations.iter()).map(|_| ()).map_err(|error| error.to_string())
    }
}
impl<Op> MutationKind<Nest3dSnapshot, Op> for CreatePart
where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<CreatePart> + From<DeletePart> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "create", entity: "part", kind: "create-part", record: "CreatedPart" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native(&format!("Create part \"{}\"", self.part.id), &format!("Teil \"{}\" anlegen", self.part.id)) }
    fn target(&self) -> Vec<String> { vec![self.part.id.clone()] }
}
impl<Op> protocol::ColdMutationKind<Nest3dSnapshot, Op> for CreatePart
where Op: protocol::ColdMutation<Nest3dSnapshot, ReferenceDiff = Nest3dDiff> + protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<CreatePart> + From<DeletePart> {
    fn diff(&self, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
        if base.part(&self.part.id).is_some() { return duplicate("part", &self.part.id); }
        let (placements, reservations, inverse) = match self.plan(base) { Ok(plan) => plan, Err(reason) => return invalid(reason, &self.part.id) };
        if let Err(reason) = self.admit::<Op>(inverse) { return invalid(format!("creation cannot be recorded: {reason}"), &self.part.id); }
        let mut parts = base.parts.clone();
        parts.push(self.part.clone());
        parts.sort_by(|a, b| a.id.cmp(&b.id));
        outcome(Nest3dDiff { parts: Nest3dPartsDelta::between(&base.parts, &parts), placements: Nest3dPlacementsDelta::between(&base.placements, &placements), waiting_reservations: Nest3dReservationsDelta::between(&base.waiting_reservations, &reservations), ..Default::default() })
    }
    fn inverse(&self, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        let Ok((_, _, inverse)) = self.plan(base) else { return Ok(Vec::new()) };
        if self.admit::<Op>(inverse.clone()).is_err() { return Ok(Vec::new()); }
        Ok(vec![inverse.into()])
    }
}
