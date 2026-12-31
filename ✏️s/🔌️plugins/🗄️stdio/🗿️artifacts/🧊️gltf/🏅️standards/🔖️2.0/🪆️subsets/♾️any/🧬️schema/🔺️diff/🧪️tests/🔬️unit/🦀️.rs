use crate::{standards::v2_0::subsets::any::schema::snapshot::GltfAccessorType, standards::v2_0::subsets::any::schema::snapshot::GltfComponentType};
use crate::{standards::v2_0::subsets::any::schema::snapshot::GltfAccessor, standards::v2_0::subsets::any::schema::snapshot::GltfAnimation, standards::v2_0::subsets::any::schema::snapshot::GltfAsset, standards::v2_0::subsets::any::schema::snapshot::GltfBuffer, standards::v2_0::subsets::any::schema::snapshot::GltfBufferView, standards::v2_0::subsets::any::schema::snapshot::GltfCamera, standards::v2_0::subsets::any::schema::snapshot::GltfCameraProjection, standards::v2_0::subsets::any::schema::snapshot::GltfImage, standards::v2_0::subsets::any::schema::snapshot::GltfJson, standards::v2_0::subsets::any::schema::snapshot::GltfMaterial, standards::v2_0::subsets::any::schema::snapshot::GltfMesh, standards::v2_0::subsets::any::schema::snapshot::GltfNode, standards::v2_0::subsets::any::schema::snapshot::GltfPrimitive, standards::v2_0::subsets::any::schema::snapshot::GltfSampler, standards::v2_0::subsets::any::schema::snapshot::GltfScene, standards::v2_0::subsets::any::schema::snapshot::GltfSkin, standards::v2_0::subsets::any::schema::snapshot::GltfSourceForm, standards::v2_0::subsets::any::schema::snapshot::GltfTexture};
use crate::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;
use crate::standards::v2_0::subsets::any::schema::snapshot::GltfPerspective;
use crate::standards::v2_0::subsets::any::schema::snapshot::GltfDocument;
#[allow(unused_imports)]
use crate::{standards::v2_0::subsets::any::schema::snapshot::GltfAlphaMode, standards::v2_0::subsets::any::schema::snapshot::GltfAnimationChannel, standards::v2_0::subsets::any::schema::snapshot::GltfAnimationSampler, standards::v2_0::subsets::any::schema::snapshot::GltfMorphTarget, standards::v2_0::subsets::any::schema::snapshot::GltfNormalTextureInfo, standards::v2_0::subsets::any::schema::snapshot::GltfOcclusionTextureInfo, standards::v2_0::subsets::any::schema::snapshot::GltfOrthographic, standards::v2_0::subsets::any::schema::snapshot::GltfPbrMetallicRoughness, standards::v2_0::subsets::any::schema::snapshot::GltfSparseAccessor, standards::v2_0::subsets::any::schema::snapshot::GltfTextureInfo};
#[allow(unused_imports)]
use crate::{standards::v2_0::subsets::any::schema::snapshot::GltfSparseIndices, standards::v2_0::subsets::any::schema::snapshot::GltfSparseValues};
#[allow(unused_imports)]
use framework_schema::ArtifactSchema;
#[allow(unused_imports)]
use protocol::os_spr::command::DiffAlgebra;
#[allow(unused_imports)]
use protocol::MutationDiff;
use protocol::ColdMutationDiff;
use crate::standards::v2_0::subsets::any::schema::diff::*;
use crate::standards::v2_0::subsets::any::schema::diff_aggregate::*;
use crate::standards::v2_0::subsets::any::schema::snapshot_root::STDIO_GLTF_DOCUMENT_SCHEMA;

//#region 🔖️Fixtures
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn scene(seed: usize) -> GltfScene {
    GltfScene { nodes: vec![seed, seed + 1], name: Some(format!("scene{seed}")), extensions: None, extras: None }
}
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn node(seed: usize) -> GltfNode {
    GltfNode { children: vec![seed], mesh: Some(seed), name: Some(format!("node{seed}")), ..GltfNode::default() }
}
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn mesh(seed: usize) -> GltfMesh {
    GltfMesh { primitives: vec![GltfPrimitive { attributes: vec![("POSITION".into(), seed)], material: Some(seed), mode: Some(4), ..GltfPrimitive::default() }], name: Some(format!("mesh{seed}")), ..GltfMesh::default() }
}
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn accessor(seed: usize) -> GltfAccessor {
    GltfAccessor {
        buffer_view: Some(seed),
        byte_offset: 0,
        component_type: GltfComponentType::Float,
        normalized: false,
        count: seed + 1,
        kind: GltfAccessorType::Vec3,
        max: Some(vec![1.0]),
        min: Some(vec![0.0]),
        sparse: None,
        name: Some(format!("acc{seed}")),
        extensions: None,
        extras: None,
    }
}
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn material(seed: usize) -> GltfMaterial {
    GltfMaterial { name: Some(format!("mat{seed}")), double_sided: seed % 2 == 0, ..GltfMaterial::default() }
}
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn buffer_meta(seed: usize) -> GltfBuffer {
    GltfBuffer { byte_length: seed * 4, uri: None, name: Some(format!("buf{seed}")), extensions: None, extras: None }
}
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn animation(seed: usize) -> GltfAnimation {
    GltfAnimation { name: Some(format!("anim{seed}")), ..GltfAnimation::default() }
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn base_snapshot() -> GltfSnapshot {
    GltfSnapshot {
        schema: STDIO_GLTF_DOCUMENT_SCHEMA.into(),
        document: GltfDocument {
            asset: GltfAsset { version: "2.0".into(), generator: Some("semio".into()), ..GltfAsset::default() },
            scene: Some(0),
            scenes: vec![scene(0), scene(1)],
            nodes: vec![node(0), node(1), node(2)],
            meshes: vec![mesh(0), mesh(1)],
            accessors: vec![accessor(0), accessor(1)],
            buffer_views: vec![],
            buffers: vec![buffer_meta(0)],
            materials: vec![material(0), material(1)],
            animations: vec![animation(0)],
            extensions_used: vec!["KHR_materials_unlit".into()],
            ..GltfDocument::default()
        },
        buffers: vec![vec![1, 2, 3, 4]],
        source_form: GltfSourceForm::Json,
     omitted_opaque_glb_chunks: false }
}
//#endregion 🔖️Fixtures

//#region 🔖️AbsorbCanonicalCases
/// 🧪️ Canonical absorb case 1: `Insert(2,x)` then `Remove(0)` → `{removed:[0], added:[(1,x)]}`.
#[test]
fn absorb_law_insert_then_remove_before_shifts_index() {
    let n = node(9);
    let mut d1 = GltfNodesDiff { added: vec![GltfAdded { index: 2, item: n.clone() }], ..Default::default() };
    let d2 = GltfNodesDiff { removed: vec![0], ..Default::default() };
    d1.absorb(d2);
    assert_eq!(d1.removed, vec![0]);
    assert_eq!(d1.added, vec![GltfAdded { index: 1, item: n }]);
    assert!(d1.modified.is_empty());
}

/// 🧪️ Canonical absorb case 2: `Insert(2,f)` then `Insert(2,g)` → BOTH survive.
#[test]
fn absorb_law_insert_insert_same_index_both_survive() {
    let f = node(1);
    let g = node(2);
    let mut d1 = GltfNodesDiff { added: vec![GltfAdded { index: 2, item: f.clone() }], ..Default::default() };
    let d2 = GltfNodesDiff { added: vec![GltfAdded { index: 2, item: g.clone() }], ..Default::default() };
    d1.absorb(d2);
    assert_eq!(d1.added, vec![GltfAdded { index: 2, item: g }, GltfAdded { index: 3, item: f }]);
}

/// 🧪️ Canonical absorb case 3: `Insert(1,f)` then `SetField(1,name)` patches INTO the added
/// payload -- merged has only `added`, no separate `modified` entry.
#[test]
fn absorb_law_insert_then_set_field_patches_into_added() {
    let f = node(1);
    let mut d1 = GltfNodesDiff { added: vec![GltfAdded { index: 1, item: f.clone() }], ..Default::default() };
    let d2 = GltfNodesDiff { modified: vec![GltfModified { index: 1, diff: GltfNodeDiff { name: Some(Some("renamed".into())), ..Default::default() } }], ..Default::default() };
    d1.absorb(d2);
    assert!(d1.modified.is_empty());
    assert_eq!(d1.added.len(), 1);
    assert_eq!(d1.added[0].item.name, Some("renamed".to_string()));
    assert_eq!(d1.added[0].index, 1);
}

/// 🧪️ Canonical absorb case 4 (id-keyed-collection-analog / modify-of-removed): `Remove(0)`
/// then `Modify(0)` (post-remove index 0 refers to a DIFFERENT surviving base item) must NOT
/// corrupt the removed item and must attach the d2 patch to the correct transported base index.
#[test]
fn absorb_law_remove_then_modify_transports_to_correct_surviving_item() {
    let mut d1 = GltfNodesDiff { removed: vec![0], ..Default::default() };
    let d2 = GltfNodesDiff { modified: vec![GltfModified { index: 0, diff: GltfNodeDiff { name: Some(Some("x".into())), ..Default::default() } }], ..Default::default() };
    d1.absorb(d2);
    assert_eq!(d1.removed, vec![0]);
    assert_eq!(d1.modified.len(), 1);
    assert_eq!(d1.modified[0].index, 1, "d2's patch at post-remove position 0 must transport to BASE index 1");
}

//#endregion 🔖️InverseLaw

//#region 🔖️FieldSweep
/// 🎯️ Shared field-sweep fixture: `sweep_a`/`sweep_b` differ in EVERY mutable field, incl.
/// every tri-state exercising `Some(None)`, with asymmetric collection lengths split across
/// both `between()` directions (F1's structural trap). Factored out of
/// `field_sweep_covers_every_mutable_field` (its original owner) so `diff_codec_text_binary_
/// roundtrip_law` (`HandcraftedDiffCodec` tests, further down) can reuse the exact same
/// comprehensive diff rather than re-deriving a second copy. `pub(super)` (not private) so the
/// sibling `handcrafted_diff_codec_tests` module can reach it via `super::tests::sweep_a()`.
pub(crate) fn sweep_a() -> GltfSnapshot {
    GltfSnapshot {
        schema: STDIO_GLTF_DOCUMENT_SCHEMA.into(),
        document: GltfDocument {
            asset: GltfAsset { version: "2.0".into(), generator: Some("a-tool".into()), copyright: Some("(c) a".into()), min_version: Some("2.0".into()), extensions: Some(GltfJson::Bool(true)), extras: Some(GltfJson::String("a".into())) },
            scene: Some(0),
            scenes: vec![scene(0), scene(1)],
            nodes: vec![node(0), node(1)],
            meshes: vec![mesh(0), mesh(1)],
            accessors: vec![accessor(0), accessor(1)],
            buffer_views: vec![GltfBufferView { buffer: 0, byte_offset: 0, byte_length: 4, byte_stride: None, target: None, name: None, extensions: None, extras: None }],
            buffers: vec![buffer_meta(0), buffer_meta(1)],
            materials: vec![material(0), material(1)],
            textures: vec![GltfTexture { sampler: Some(0), source: Some(0), name: None, extensions: None, extras: None }],
            images: vec![GltfImage { uri: Some("a.png".into()), ..Default::default() }],
            samplers: vec![GltfSampler::default()],
            skins: vec![GltfSkin { joints: vec![0, 1], ..Default::default() }],
            animations: vec![animation(0), animation(1)],
            cameras: vec![],
            extensions_used: vec!["KHR_a".into()],
            extensions_required: vec!["KHR_a".into()],
            extensions: Some(GltfJson::Object(vec![("KHR_a".into(), GltfJson::Object(vec![]))])),
            extras: Some(GltfJson::String("sweep-a-extras".into())),
        },
        buffers: vec![vec![1, 2], vec![3, 4]],
        source_form: GltfSourceForm::Json,
     omitted_opaque_glb_chunks: false }
}
pub(crate) fn sweep_b() -> GltfSnapshot {
    GltfSnapshot {
        schema: STDIO_GLTF_DOCUMENT_SCHEMA.into(),
        document: GltfDocument {
            asset: GltfAsset { version: "2.1".into(), generator: None, copyright: None, min_version: None, extensions: None, extras: None },
            scene: None,
            scenes: vec![scene(9)],
            nodes: vec![node(9), node(10), node(11)],
            meshes: vec![mesh(9)],
            accessors: vec![accessor(9)],
            buffer_views: vec![],
            buffers: vec![buffer_meta(9)],
            materials: vec![material(9), material(10), material(11)],
            textures: vec![],
            images: vec![],
            samplers: vec![],
            skins: vec![],
            animations: vec![],
            cameras: vec![GltfCamera {
                projection: GltfCameraProjection::Perspective(GltfPerspective { aspect_ratio: Some(1.5), yfov: 0.8, zfar: Some(100.0), znear: 0.1, extensions: None, extras: None }),
                name: Some("cam".into()),
                extensions: None,
                extras: None,
            }],
            extensions_used: vec![],
            extensions_required: vec![],
            extensions: None,
            extras: None,
        },
        buffers: vec![vec![9]],
        source_form: GltfSourceForm::Glb,
     omitted_opaque_glb_chunks: false }
}

#[test]
fn touched_regions_are_stable_precise_for_modification_and_conservative_for_transport() {
    use protocol::DiffRegions as _;
    let modified = GltfDiff {
        nodes: Some(GltfNodesDiff { modified: vec![GltfModified { index: 3, diff: GltfNodeDiff { translation: Some(Some([1.0, 2.0, 3.0])), ..Default::default() } }], ..Default::default() }),
        buffer_bytes: Some(GltfBufferBytesDiff { modified: vec![GltfModified { index: 2, diff: vec![1, 2] }], ..Default::default() }),
        ..Default::default()
    };
    assert_eq!(modified.touches().paths, vec!["buffers/2", "document/nodes/3/transform"]);
    let structural = GltfDiff { nodes: Some(GltfNodesDiff { removed: vec![1], ..Default::default() }), ..Default::default() };
    assert_eq!(structural.touches().paths, vec!["document/nodes"]);
}
//#endregion 🔖️FieldSweep
