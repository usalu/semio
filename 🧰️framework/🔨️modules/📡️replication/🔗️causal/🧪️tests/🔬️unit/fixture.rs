use super::*;

//#region 🧸️Fixtures
// Dummy (P=i64, Op=CausalAddOp) pair: the smallest possible Mutation/MutationDiff impl,
// reused across this file's tests instead of a real technology's op set.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct CausalAddDiff {
    pub(super) delta: i64,
}
impl semio_framework_value::ToValue for CausalAddDiff {
    fn to_value(&self) -> semio_framework_value::DslValue {
        semio_framework_value::DslValue::object([("delta".to_string(), semio_framework_value::ToValue::to_value(&self.delta))])
    }
}
impl semio_framework_value::FromValue for CausalAddDiff {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        let entries = value.into_object()?;
        let delta = entries.iter().find(|(k, _)| k == "delta").map_or(Ok(0), |(_, v)| semio_framework_value::FromValue::from_value(v.clone()))?;
        Ok(Self { delta })
    }
}
impl semio_framework_mutation_diff::DiffAlgebra<i64> for CausalAddDiff {

    fn is_empty(&self) -> bool {
        self.delta == 0
    }
}

impl semio_framework_mutation_diff::ColdDiffAlgebra<i64> for CausalAddDiff {
    fn inverse(&self, _base: &i64) -> Self {
        Self { delta: -self.delta }
    }
}
impl semio_framework_mutation_diff::MutationDiff<i64> for CausalAddDiff {


}

impl semio_framework_mutation_diff::ColdMutationDiff<i64> for CausalAddDiff {
    fn absorb(&mut self, other: Self) {
        self.delta += other.delta;
    }

    fn apply(&self, base: &mut i64, _capability: semio_framework_mutation_diff::ApplyCapability) -> semio_framework_mutation_diff::MutationApplyResult<()> {
        *base += self.delta;
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct CausalAddOp {
    pub(super) delta: i64,
}
impl semio_framework_value::ToValue for CausalAddOp {
    fn to_value(&self) -> semio_framework_value::DslValue {
        semio_framework_value::DslValue::object([("delta".to_string(), semio_framework_value::ToValue::to_value(&self.delta))])
    }
}
impl semio_framework_value::FromValue for CausalAddOp {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        let entries = value.into_object()?;
        let delta = entries.iter().find(|(k, _)| k == "delta").map_or(Ok(0), |(_, v)| semio_framework_value::FromValue::from_value(v.clone()))?;
        Ok(Self { delta })
    }
}
pub(super) const CAUSAL_ADD_DESCRIPTOR: semio_framework_replication_mutation::MutationLeafDescriptor = semio_framework_replication_mutation::MutationLeafDescriptor {
    schema_version: 1,
    owner: "🧰️framework/🔨️modules/📡️replication/🔗️causal/🧪️tests/🧫️fixtures/🧬️mutations/➕️causal-add",
    semantic_kind: "causal-add",
    display_name: "Causal Add",
    emoji: "➕️",
    aggregate_variant: "CausalAddOp",
    payload_schema: "🦀️.rs#CausalAddOp",
    text_opcode: None,
    binary_tag: None,
    invertibility: semio_framework_replication_mutation::MutationInvertibility::ExplicitMutation,
    diff_participation: semio_framework_replication_mutation::MutationDiffParticipation::ApplyOnly,
    outcome_classes: &[semio_framework_replication_mutation::MutationOutcomeClass::Applied],
    composition: semio_framework_replication_mutation::MutationComposition::Atomic,
    required_language_surfaces: &[semio_framework_replication_mutation::MutationLanguageSurface::Rust, semio_framework_replication_mutation::MutationLanguageSurface::Binary],
};
impl semio_framework_replication_mutation::Mutation<i64> for CausalAddOp {
    type Diff = CausalAddDiff;
    const DESCRIPTORS: &'static [semio_framework_replication_mutation::MutationLeafDescriptor] = &[CAUSAL_ADD_DESCRIPTOR];
    fn descriptor(&self) -> &'static semio_framework_replication_mutation::MutationLeafDescriptor {
        &CAUSAL_ADD_DESCRIPTOR
    }


}

impl semio_framework_replication_mutation::ColdMutation<i64> for CausalAddOp {
    type ReferenceDiff = CausalAddDiff;
    fn diff(&self, _base: &i64) -> semio_framework_replication_mutation::MutationOutcome<CausalAddDiff> {
        semio_framework_replication_mutation::MutationOutcome::new(CausalAddDiff { delta: self.delta })
    }
    fn inverse(&self, _base: &i64) -> Result<Vec<Self>, semio_framework_value::ValueError> {
    Ok((|| {
        vec![CausalAddOp { delta: -self.delta }]
    
    })())
}
}
/// 🎯️ Hand-written (no `os_dsl::DslOps` derive in this dependency-free fixture): `format
/// u8 (=1) | delta i64 LE`.
impl semio_framework_replication_codec::OpBinary for CausalAddOp {
    fn encode_op(&self) -> Result<Vec<u8>, semio_framework_replication_error::ProtocolError> {
        let mut out = vec![1u8];
        out.extend_from_slice(&self.delta.to_le_bytes());
        Ok(out)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, semio_framework_replication_error::ProtocolError> {
        if bytes.len() != 9 || bytes[0] != 1 {
            return Err(semio_framework_replication_error::ProtocolError::Malformed { what: "causal add op", offset: 0, detail: "expected 9 bytes, format 1".to_string() });
        }
        let mut delta_bytes = [0u8; 8];
        delta_bytes.copy_from_slice(&bytes[1..9]);
        Ok(CausalAddOp { delta: i64::from_le_bytes(delta_bytes) })
    }
}
impl MutationTransform<i64> for CausalAddOp {
    fn transform(&self, against: &Self) -> TransformOutcome<Self> {
        if self.delta == against.delta {
            TransformOutcome::Unchanged(self.clone())
        } else if self.delta == 0 {
            TransformOutcome::Conflict("zero delta cannot transform".to_string())
        } else {
            TransformOutcome::Transformed(CausalAddOp { delta: self.delta + against.delta })
        }
    }
}

pub(super) fn sample_envelope(id: &str, deps: Vec<&str>) -> MutationEnvelope {
    MutationEnvelope {
        mutation_id: semio_framework_replication_ids::MutationId(id.into()),
        document_id: semio_framework_replication_ids::ArtifactId("document-1".into()),
        actor: semio_framework_replication_ids::ActorId("actor-1".into()),
        dependencies: deps.into_iter().map(|dep| semio_framework_replication_ids::MutationId(dep.into())).collect(),
        observed: None,
        target: Vec::new(),
        diff: ArtifactDiff { schema: semio_framework_replication_ids::SchemaId("diff.v1".into()), payload: CausalPayload::try_from_slice(id.as_bytes()).unwrap() },
        inverse: InverseMutation { schema: semio_framework_replication_ids::SchemaId("diff.v1".into()), payload: Default::default() },
        timestamp: semio_framework_replication_ids::HybridLogicalTimestamp::new(1, 0),
        transaction: None, verb: None, line: None,
        references: None,
    }
}

