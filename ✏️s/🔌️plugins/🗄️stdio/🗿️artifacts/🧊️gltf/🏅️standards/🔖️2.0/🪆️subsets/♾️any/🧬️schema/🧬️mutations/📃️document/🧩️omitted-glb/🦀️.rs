//! 🧩️ Persisted provenance of opaque GLB chunks omitted by import.
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::{reject, rejection_outcome, GltfTopLevelMutationRejection};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::{diff::GltfDiff, snapshot::GltfSnapshot};

pub const ID: &str = "s.stdio.gltf.mutation.change-omitted-opaque-glb-chunks.v1";
pub const TOUCHED_PATHS: &[&str] = &["omittedOpaqueGlbChunks"];
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GltfChangeOmittedOpaqueGlbChunksPayload { pub value: bool }

pub fn validate(payload: &GltfChangeOmittedOpaqueGlbChunksPayload, base: &GltfSnapshot) -> Result<(), GltfTopLevelMutationRejection> {
    if payload.value == base.omitted_opaque_glb_chunks { return Err(reject("gltf.mutation.no-observable-change", "omittedOpaqueGlbChunks", "value already has this value")); }
    Ok(())
}
pub fn plan(payload: &GltfChangeOmittedOpaqueGlbChunksPayload, base: &GltfSnapshot) -> Result<GltfDiff, GltfTopLevelMutationRejection> {
    validate(payload, base)?;
    Ok(GltfDiff { omitted_opaque_glb_chunks: Some(payload.value), ..Default::default() })
}
pub fn inverse<Op>(payload: &GltfChangeOmittedOpaqueGlbChunksPayload, base: &GltfSnapshot) -> Vec<Op>
where Op: From<ChangeOmittedOpaqueGlbChunksMutation> {
    if validate(payload, base).is_err() { return Vec::new(); }
    vec![mutation(GltfChangeOmittedOpaqueGlbChunksPayload { value: base.omitted_opaque_glb_chunks })]
}
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol, payload = Apply)]
#[value(tag = "phase", content = "value", rename_all = "camelCase")]
pub enum ChangeOmittedOpaqueGlbChunksMutation { Apply(GltfChangeOmittedOpaqueGlbChunksPayload) }
pub fn mutation<Op: From<ChangeOmittedOpaqueGlbChunksMutation>>(payload: GltfChangeOmittedOpaqueGlbChunksPayload) -> Op { Op::from(ChangeOmittedOpaqueGlbChunksMutation::Apply(payload)) }
impl<Op> protocol::MutationKind<GltfSnapshot, Op> for ChangeOmittedOpaqueGlbChunksMutation
where Op: protocol::Mutation<GltfSnapshot, Diff = GltfDiff> + From<ChangeOmittedOpaqueGlbChunksMutation> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "omitted-opaque-glb-chunks", kind: "change-omitted-opaque-glb-chunks", record: "ChangedOmittedOpaqueGlbChunks" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Change omitted GLB chunk provenance", "Herkunft nicht übernommener GLB-Chunks ändern") }
    fn target(&self) -> Vec<String> { vec!["omitted-opaque-glb-chunks".to_string()] }
}
impl<Op> protocol::ColdMutationKind<GltfSnapshot, Op> for ChangeOmittedOpaqueGlbChunksMutation
where Op: protocol::ColdMutation<GltfSnapshot, ReferenceDiff = GltfDiff> + From<ChangeOmittedOpaqueGlbChunksMutation> {
    fn diff(&self, base: &GltfSnapshot) -> protocol::MutationOutcome<GltfDiff> {
        match self { Self::Apply(payload) => match plan(payload, base) { Ok(diff) => protocol::MutationOutcome::new(diff), Err(error) => rejection_outcome(&error.code, &error.path, error.detail) } }
    }
    fn inverse(&self, base: &GltfSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        match self { Self::Apply(payload) => Ok(inverse(payload, base)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provenance_change_rejects_an_unchanged_value() {
        let base = GltfSnapshot::default();
        assert!(validate(&GltfChangeOmittedOpaqueGlbChunksPayload { value: false }, &base).is_err());
        assert_eq!(plan(&GltfChangeOmittedOpaqueGlbChunksPayload { value: true }, &base).unwrap().omitted_opaque_glb_chunks, Some(true));
    }
}
