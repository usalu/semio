//! 📤️ Funded original-Source wrapping and one-row CreateSolid emission.
use super::{AddSolid, ring::{IdentitySequence, SourceOwned}};
use semio_framework_value::{RetainedAllocationEffect, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneProgress, RetainedCloneStep};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSolid;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;
use semio_s_artifact_fem_3d_mesh_solids::standards::v1::subsets::any::schema::mutations::create_solid::CreateSolid;
use semio_plugin::{Emit, NoConfigMutation};

/// 🧱️ Moves the original payload and its separately funded birth fields into one solid without allocating.
pub fn assemble_solid(
    payload: &mut Option<SourceOwned<AddSolid>>,
    id: &mut Option<SourceOwned<String>>,
    identities: &mut Option<SourceOwned<Vec<Vec<String>>>>,
    rectangle: &mut Option<SourceOwned<Vec<[f64; 2]>>>,
    default_name: &mut Option<SourceOwned<String>>,
    output: &mut Option<SourceOwned<FemSolid>>,
    effect: &mut RetainedAllocationEffect<'_>,
) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
    use std::mem::size_of;
    let mut work = 0;
    let mut run = || -> Result<_, ValueError> {
        let source = payload.as_ref().ok_or_else(|| ValueError::invariant("solid payload is absent"))?;
        let original = source.get().ok_or_else(|| ValueError::invariant("solid payload was returned"))?;
        let issuer = source.issuer();
        let needs_rectangle = original.outline.is_none(); let needs_name = original.name.is_none();
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(issuer) || output.is_some()
            || id.as_ref().is_none_or(|value| value.issuer() != issuer || value.get().is_none())
            || identities.as_ref().is_none_or(|value| value.issuer() != issuer || value.get().is_none())
            || needs_rectangle != rectangle.is_some() || needs_name != default_name.is_some()
            || rectangle.as_ref().is_some_and(|value| value.issuer() != issuer || value.get().is_none())
            || default_name.as_ref().is_some_and(|value| value.issuer() != issuer || value.get().is_none()) {
            return Err(ValueError::invariant("solid assembly Source or fields differ"));
        }
        let bytes = size_of::<Option<SourceOwned<AddSolid>>>() + size_of::<Option<SourceOwned<String>>>() * 2
            + size_of::<Option<SourceOwned<Vec<Vec<String>>>>>() + size_of::<Option<SourceOwned<Vec<[f64; 2]>>>>()
            + size_of::<Option<SourceOwned<FemSolid>>>() + size_of::<FemSolid>();
        let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let admitted = effect.performed(1)?; work = 1;
        if !admitted { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "solid assembly exceeded its Work")); }
        fn take<T>(slot: &mut Option<SourceOwned<T>>) -> T { let mut owner = slot.take().expect("funded original field"); owner.take_value().expect("funded original value") }
        let original = take(payload); let id = take(id); let footprint_vertex_ids = take(identities);
        let outline = match original.outline { Some(points) => points, None => take(rectangle) };
        let name = match original.name { Some(name) => name, None => take(default_name) };
        let solid = FemSolid { id, name, outline, holes: original.holes.unwrap_or_default(), footprint_vertex_ids, base_z: original.base_z.unwrap_or(0.0), height: original.height, layers: original.layers.map_or(1, |layers| layers as usize), mesh_size: original.mesh_size, material_id: original.material_id, axis: original.axis.unwrap_or_default() };
        *output = Some(SourceOwned::new(issuer, solid));
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    };
    let result = run(); RetainedWorkOutcome { result, work }
}

/// 📤️ Wraps an already funded solid into its typed mutation without allocating new backing.
pub fn wrap_create_solid(solid: &mut Option<SourceOwned<FemSolid>>, output: &mut Option<SourceOwned<Fem3dMutation>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
    let Some(source) = solid.as_mut() else { return RetainedWorkOutcome { result: Err(ValueError::invariant("funded solid is absent")), work: 0 }; };
    let turn = source.transform_into(output, |solid| Fem3dMutation::CreateSolid(CreateSolid { solid, index: None }), effect);
    if matches!(&turn.result, Ok(RetainedCloneStep::Complete(_))) { *solid = None; }
    turn
}

/// 🧳️ Holds the exact one-row backing and its Source across separate publication turns.
pub struct CreateSolidEmission {
    issuer: OriginalSourceTurnIssuerIdentity,
    rows: Option<IdentitySequence<Fem3dMutation>>,
    vector: Option<SourceOwned<Vec<Fem3dMutation>>>,
    admitted: bool,
    closing: bool,
}

impl CreateSolidEmission {
    /// 🌱️ Binds the actual Source before admitting the one-row backing.
    pub fn new(issuer: OriginalSourceTurnIssuerIdentity) -> Self { Self { issuer, rows: None, vector: None, admitted: false, closing: false } }

    /// 🧺️ Admits exactly one mutation row under the Source effect.
    pub fn admit(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        if self.admitted || self.closing { return RetainedWorkOutcome { result: Err(ValueError::invariant("CreateSolid emission admission is closed")), work: 0 }; }
        let turn = IdentitySequence::admit_into(1, self.issuer, &mut self.rows, effect);
        if matches!(&turn.result, Ok(RetainedCloneStep::Complete(_))) { self.admitted = true; }
        turn
    }

    /// 📥️ Moves the already funded typed mutation into its reserved row.
    pub fn push(&mut self, mutation: &mut Option<SourceOwned<Fem3dMutation>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        if self.closing || self.vector.is_some() { return RetainedWorkOutcome { result: Err(ValueError::invariant("CreateSolid emission cannot accept a row")), work: 0 }; }
        match self.rows.as_mut() { Some(rows) => rows.push_owned(mutation, effect), None => RetainedWorkOutcome { result: Err(ValueError::invariant("CreateSolid emission backing is absent")), work: 0 } }
    }

    /// 📤️ Seals the row or transforms the sealed vector into an owned Emit on the next turn.
    pub fn finish(&mut self, output: &mut Option<SourceOwned<Emit<Fem3dMutation, NoConfigMutation>>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        if self.closing { return RetainedWorkOutcome { result: Err(ValueError::invariant("CreateSolid emission is closing")), work: 0 }; }
        if let Some(vector) = self.vector.as_mut() {
            let turn = vector.transform_into(output, Emit::mutations, effect);
            if matches!(&turn.result, Ok(RetainedCloneStep::Complete(_))) { self.vector = None; }
            return turn;
        }
        let Some(rows) = self.rows.as_mut() else { return RetainedWorkOutcome { result: Err(ValueError::invariant("CreateSolid emission backing is absent")), work: 0 }; };
        let turn = rows.return_owned(&mut self.vector, effect);
        if matches!(&turn.result, Ok(RetainedCloneStep::Complete(_))) { self.rows = None; }
        turn
    }

    /// ♻️ Stops publication before returning the actual staged vector.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// ♻️ Returns the staged row vector for original controlled retirement.
    pub fn cancel(&mut self, output: &mut Option<Vec<Fem3dMutation>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        if !self.closing { return RetainedWorkOutcome { result: Err(ValueError::invariant("CreateSolid emission is not closing")), work: 0 }; }
        if let Some(vector) = self.vector.as_mut() {
            let turn = vector.return_into(output, effect);
            if matches!(&turn.result, Ok(RetainedCloneStep::Complete(_))) { self.vector = None; }
            return turn;
        }
        let Some(rows) = self.rows.as_mut() else { return RetainedWorkOutcome { result: Err(ValueError::invariant("CreateSolid emission has no backing")), work: 0 }; };
        let turn = rows.return_into(false, output, effect);
        if matches!(&turn.result, Ok(RetainedCloneStep::Complete(_))) { self.rows = None; }
        turn
    }

    /// 🪫️ Reports whether all emission backing has been handed off or returned.
    pub fn terminal_is_empty(&self) -> bool { self.rows.is_none() && self.vector.is_none() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::aggregate::tests::{close, stock, turn};
    use semio_framework_value_testing_effect_bank::{EffectBank, Wallet};

    #[test]
    fn funded_solid_emission_preserves_one_typed_row() {
        let mut bank = EffectBank::new(Wallet::new(stock(), 4096));
        let issuer = bank.source_witness().identity().issuer();
        let payload = AddSolid { name: Some(String::new()), outline: Some(Vec::new()), holes: Some(Vec::new()), x: 0.0, y: 0.0, width: 0.0, depth: 0.0, height: 1.0, material_id: String::new(), base_z: None, layers: None, mesh_size: None, axis: None };
        let mut payload = Some(SourceOwned::new(issuer, payload));
        let mut id = Some(SourceOwned::new(issuer, String::new()));
        let mut identities = Some(SourceOwned::new(issuer, Vec::new()));
        let (mut rectangle, mut default_name, mut solid) = (None, None, None);
        assert!(matches!(turn(&mut bank, |effect| assemble_solid(&mut payload, &mut id, &mut identities, &mut rectangle, &mut default_name, &mut solid, effect)), RetainedCloneStep::Complete(_)));
        assert!(payload.is_none() && id.is_none() && identities.is_none());
        let mut mutation = None;
        assert!(matches!(turn(&mut bank, |effect| wrap_create_solid(&mut solid, &mut mutation, effect)), RetainedCloneStep::Complete(_)));
        assert!(solid.is_none());
        let mut owner = CreateSolidEmission::new(issuer);
        turn(&mut bank, |effect| owner.admit(effect));
        turn(&mut bank, |effect| owner.push(&mut mutation, effect));
        assert!(mutation.is_none());
        let mut emission = None;
        turn(&mut bank, |effect| owner.finish(&mut emission, effect));
        turn(&mut bank, |effect| owner.finish(&mut emission, effect));
        assert!(owner.terminal_is_empty());
        let mut output = None;
        turn(&mut bank, |effect| emission.as_mut().unwrap().return_into(&mut output, effect));
        drop(emission);
        let output = output.unwrap();
        assert_eq!(output.artifact_mutations.len(), 1);
        assert!(matches!(&output.artifact_mutations[0], Fem3dMutation::CreateSolid(_)));
        close(&mut bank, output);
    }
}
