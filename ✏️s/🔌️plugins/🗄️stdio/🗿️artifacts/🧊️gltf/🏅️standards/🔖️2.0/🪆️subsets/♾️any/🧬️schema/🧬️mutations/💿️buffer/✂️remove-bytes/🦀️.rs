//! 🧬️ Direct remove-buffer-bytes mutation owner: payload, validation, typed diff, inverse, and outcomes.
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::diff::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::rejection_outcome;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::{reject, GltfTopLevelMutationRejection};
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level_collections::{patch, GltfTopLevelFamily};
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::material_animation::resident_buffer;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level_collections::require_unreferenced;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::b64_encode;

pub const ID: &str = "s.stdio.gltf.mutation.remove-buffer-bytes.v1";


#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GltfRemoveBufferBytesPayload {
    pub buffer: usize,
    pub byte_length: usize,
    pub remove_buffer_view: bool,
    pub uri: Option<String>,
}

/// 🗺️ Validates the request against `base` and answers the sparse change, empty when nothing differs.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn plan(p: &GltfRemoveBufferBytesPayload, base: &GltfSnapshot) -> Result<GltfDiff, GltfTopLevelMutationRejection> {
    let current = resident_buffer(base, p.buffer)?;
    if p.byte_length >= current.len() {
        return Err(reject("gltf.mutation.position-out-of-range", "buffers", "the kept length must be shorter than the buffer"));
    }
    let views = &base.document.buffer_views;
    let mut kept = views.len();
    if p.remove_buffer_view {
        let Some(last) = views.len().checked_sub(1).filter(|last| views[*last].buffer == p.buffer) else {
            return Err(reject("gltf.mutation.relation-absent", "document/bufferViews", "the last buffer view does not belong to this buffer"));
        };
        require_unreferenced(base, GltfTopLevelFamily::BufferViews, last)?;
        kept = last;
    }
    if views[..kept].iter().any(|view| view.buffer == p.buffer && view.byte_offset.saturating_add(view.byte_length) > p.byte_length) {
        return Err(reject("gltf.reference.in-use", "document/bufferViews", "a buffer view reaches into the removed bytes"));
    }
    let descriptor = &base.document.buffers[p.buffer];
    let mut diff = GltfDiff {
        buffers: patch(p.buffer, GltfBufferDiff { byte_length: Some(p.byte_length), uri: (descriptor.uri != p.uri).then(|| p.uri.clone()), ..Default::default() }),
        buffer_bytes: Some(GltfCollectionDiff { removed: Vec::new(), modified: vec![GltfModified { index: p.buffer, diff: current[..p.byte_length].to_vec() }], added: Vec::new(), amended: Vec::new() }),
        ..Default::default()
    };
    if p.remove_buffer_view {
        diff.buffer_views = Some(GltfCollectionDiff { removed: vec![kept], modified: Vec::new(), added: Vec::new(), amended: Vec::new() });
    }
    Ok(diff)
}

/// ↩️ The mutations that restore `base`, applied last to first.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn inverse<Op>(p: &GltfRemoveBufferBytesPayload, base: &GltfSnapshot) -> Vec<Op>
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::remove_buffer_bytes::RemoveBufferBytesMutation> + From<crate::standards::v2_0::subsets::any::schema::mutations::append_buffer_bytes::AppendBufferBytesMutation>,
{
    if !matches!(plan(p, base), Ok(diff) if diff != GltfDiff::default()) {
        return Vec::new();
    }
    let mut tail = base.buffers[p.buffer][p.byte_length..].to_vec();
    let descriptor = &base.document.buffers[p.buffer];
    let buffer_view = base.document.buffer_views.last().filter(|_| p.remove_buffer_view).cloned().map(Box::new);
    let restore_uri = descriptor.uri.is_some().then(|| mutation(GltfRemoveBufferBytesPayload { buffer: p.buffer, byte_length: descriptor.byte_length, remove_buffer_view: false, uri: descriptor.uri.clone() }));
    if restore_uri.is_some() {
        tail.push(0);
    }
    let append = crate::standards::v2_0::subsets::any::schema::mutations::append_buffer_bytes::mutation(crate::standards::v2_0::subsets::any::schema::mutations::append_buffer_bytes::GltfAppendBufferBytesPayload { buffer: p.buffer, data: b64_encode(&tail), buffer_view });
    restore_uri.into_iter().chain([append]).collect()
}

//#region 🧬️DirectMutation
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol, payload = Apply)]
#[value(tag = "phase", content = "value", rename_all = "camelCase")]
pub enum RemoveBufferBytesMutation {
    Apply(GltfRemoveBufferBytesPayload),
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn mutation<Op>(payload: GltfRemoveBufferBytesPayload) -> Op
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::remove_buffer_bytes::RemoveBufferBytesMutation>,
{
    Op::from(RemoveBufferBytesMutation::Apply(payload))
}

impl<Op> protocol::MutationKind<GltfSnapshot, Op> for RemoveBufferBytesMutation
where
    Op: protocol::Mutation<GltfSnapshot, Diff = GltfDiff> + From<RemoveBufferBytesMutation>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "remove", entity: "buffer-bytes", kind: "remove-buffer-bytes", record: "RemovedBufferBytes" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Remove Buffer Bytes", "Pufferbytes entfernen")
    }

    fn target(&self) -> Vec<String> {
        vec!["remove-buffer-bytes".to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<GltfSnapshot, Op> for RemoveBufferBytesMutation
where
    Op: protocol::ColdMutation<GltfSnapshot, ReferenceDiff = GltfDiff> + From<RemoveBufferBytesMutation> + From<crate::standards::v2_0::subsets::any::schema::mutations::append_buffer_bytes::AppendBufferBytesMutation>,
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
