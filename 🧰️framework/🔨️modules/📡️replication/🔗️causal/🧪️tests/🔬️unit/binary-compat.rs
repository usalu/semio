use crate::{ArtifactDiff, CausalPayload, InverseMutation, MutationEnvelope};
use crate::binary::{decode_envelope, encode_envelope};
use semio_framework_replication_ids::{ActorId, ArtifactId, HybridLogicalTimestamp, MutationId, SchemaId};

#[test]
fn facade_and_core_share_the_exact_binary_envelope_type() {
    let envelope = MutationEnvelope {
        mutation_id: MutationId("operation-1".into()), document_id: ArtifactId("document-1".into()),
        actor: ActorId("actor-1".into()), dependencies: vec![MutationId("operation-0".into())],
        observed: None, target: Vec::new(), diff: ArtifactDiff { schema: SchemaId("diff.v1".into()), payload: CausalPayload::try_from_slice(b"operation-1").unwrap() },
        inverse: InverseMutation { schema: SchemaId("diff.v1".into()), payload: Default::default() },
        timestamp: HybridLogicalTimestamp::new(1, 0), transaction: None, verb: None, line: None, references: None,
    };
    let _: &semio_framework_replication_causal_core::MutationEnvelope = &envelope;
    let mut bytes = Vec::new(); encode_envelope(&envelope, &mut bytes);
    let mut offset = 0;
    assert_eq!(decode_envelope(&bytes, &mut offset).unwrap(), envelope);
    assert_eq!(offset, bytes.len());
}
