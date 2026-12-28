//! 🧬️ Direct append-buffer-bytes mutation owner: payload, validation, typed diff, inverse, and outcomes.
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::diff::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::rejection_outcome;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::{reject, GltfTopLevelMutationRejection};
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level_collections::{patch};
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::material_animation::resident_buffer;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::b64_decode;

pub const ID: &str = "s.stdio.gltf.mutation.append-buffer-bytes.v1";


#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GltfAppendBufferBytesPayload {
    pub buffer: usize,
    pub data: String,
    pub buffer_view: Option<Box<GltfBufferView>>,
}

/// 🗺️ Validates the request against `base` and answers the sparse change, empty when nothing differs.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn plan(p: &GltfAppendBufferBytesPayload, base: &GltfSnapshot) -> Result<GltfDiff, GltfTopLevelMutationRejection> {
    let current = resident_buffer(base, p.buffer)?;
    let data = b64_decode(&p.data).map_err(|detail| reject("gltf.mutation.invalid-value", "data", detail))?;
    if data.is_empty() {
        return Err(reject("gltf.mutation.invalid-value", "data", "appended data must not be empty"));
    }
    let mut bytes = current.to_vec();
    bytes.extend_from_slice(&data);
    if let Some(view) = &p.buffer_view {
        if view.buffer != p.buffer || view.byte_offset.checked_add(view.byte_length).is_none_or(|end| end > bytes.len()) {
            return Err(reject("gltf.mutation.reference-out-of-range", "document/bufferViews", "the appended view must lie within the extended buffer"));
        }
    }
    let descriptor = GltfBufferDiff { byte_length: Some(bytes.len()), uri: base.document.buffers[p.buffer].uri.as_ref().map(|_| None), ..Default::default() };
    let mut diff = GltfDiff {
        buffers: patch(p.buffer, descriptor),
        buffer_bytes: Some(GltfCollectionDiff { removed: Vec::new(), modified: vec![GltfModified { index: p.buffer, diff: bytes }], added: Vec::new(), amended: Vec::new() }),
        ..Default::default()
    };
    if let Some(view) = &p.buffer_view {
        diff.buffer_views = Some(GltfCollectionDiff { removed: Vec::new(), modified: Vec::new(), added: vec![GltfAdded { index: base.document.buffer_views.len(), item: (**view).clone() }], amended: Vec::new() });
    }
    Ok(diff)
}

/// ↩️ The mutations that restore `base`, applied last to first.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn inverse<Op>(p: &GltfAppendBufferBytesPayload, base: &GltfSnapshot) -> Vec<Op>
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::remove_buffer_bytes::RemoveBufferBytesMutation>,
{
    if !matches!(plan(p, base), Ok(diff) if diff != GltfDiff::default()) {
        return Vec::new();
    }
    let buffer = &base.document.buffers[p.buffer];
    vec![crate::standards::v2_0::subsets::any::schema::mutations::remove_buffer_bytes::mutation(crate::standards::v2_0::subsets::any::schema::mutations::remove_buffer_bytes::GltfRemoveBufferBytesPayload { buffer: p.buffer, byte_length: buffer.byte_length, remove_buffer_view: p.buffer_view.is_some(), uri: buffer.uri.clone() })]
}

//#region 🧬️DirectMutation
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol, payload = Apply)]
#[value(tag = "phase", content = "value", rename_all = "camelCase")]
pub enum AppendBufferBytesMutation {
    Apply(GltfAppendBufferBytesPayload),
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn mutation<Op>(payload: GltfAppendBufferBytesPayload) -> Op
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::append_buffer_bytes::AppendBufferBytesMutation>,
{
    Op::from(AppendBufferBytesMutation::Apply(payload))
}

impl<Op> protocol::MutationKind<GltfSnapshot, Op> for AppendBufferBytesMutation
where
    Op: protocol::Mutation<GltfSnapshot, Diff = GltfDiff> + From<AppendBufferBytesMutation>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "append", entity: "buffer-bytes", kind: "append-buffer-bytes", record: "AppendedBufferBytes" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Append Buffer Bytes", "Pufferbytes anhängen")
    }

    fn target(&self) -> Vec<String> {
        vec!["append-buffer-bytes".to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<GltfSnapshot, Op> for AppendBufferBytesMutation
where
    Op: protocol::ColdMutation<GltfSnapshot, ReferenceDiff = GltfDiff> + From<AppendBufferBytesMutation> + From<crate::standards::v2_0::subsets::any::schema::mutations::remove_buffer_bytes::RemoveBufferBytesMutation>,
{
    fn diff(&self, base: &GltfSnapshot) -> protocol::MutationOutcome<GltfDiff> {
        match self {
            Self::Apply(payload) => match plan(payload, base) {
                Ok(diff) => protocol::MutationOutcome::new(diff),
                Err(error) => rejection_outcome(&error.code, &error.path, error.detail),
            },
        }
    }
    fn inverse(&self, base: &GltfSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        match self {
            Self::Apply(payload) => Ok(inverse(payload, base)),
        }
    }
}
//#endregion 🧬️DirectMutation
