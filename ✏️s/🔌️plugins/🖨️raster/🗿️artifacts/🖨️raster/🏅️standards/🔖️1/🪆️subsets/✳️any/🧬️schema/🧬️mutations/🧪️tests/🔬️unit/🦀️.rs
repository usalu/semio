use semio_s_artifact_raster_raster_diff::RasterDiff;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::text::{apply_raster_mutation_json, undo_raster_mutation_json};
use semio_s_artifact_raster_raster_mutations::*;
use semio_s_artifact_raster_raster_model::{layer_name, layer_visible};
use semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot;
use semio_s_artifact_raster_raster_model::{RasterImageAsset, RasterLayerMask, RasterLayerNode, RasterOwnedMap, RasterTransform, RASTER_DOCUMENT_SCHEMA};
use protocol::{ColdMutation, Mutation};

use semio_os_kernel as vcs;
use store::{os_store::document_materialize::create_document_envelope, os_store::store_schema::ArtifactCommand};

fn pixel_layer(id: &str, name: &str) -> RasterLayerNode {
    RasterLayerNode::Pixel { id: id.into(), name: name.into(), visible: true, locked: false, clipping: false, alpha_locked: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, width: Some(512), height: Some(512), image_key: None, content: None, style: None }
}

/// 🖼️ Real, decodable 1x1 RGBA PNGs (not arbitrary placeholder bytes) — `add-layer-asset` now
/// routes through the real `s.stdio.semio/v1/image` png codec bridge
/// (`semio_s_artifact_raster_raster_mutations::mint_raster_asset_child`), so `AddLayerAsset`'s inverse can only
/// recover a faithful prior asset from the working-scene cache if the payload actually decodes.
const SEED_ASSET_PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 218, 99, 224, 18, 145, 251, 15, 0, 1, 164, 1, 60, 76, 213, 28, 167, 0, 0, 0, 0, 73, 69, 78,
    68, 174, 66, 96, 130,
];
const ABC_ASSET_PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 218, 99, 56, 49, 45, 229, 63, 0, 6, 174, 2, 194, 232, 197, 127, 29, 0, 0, 0, 0, 73, 69, 78,
    68, 174, 66, 96, 130,
];

fn round_trip(snapshot: &RasterSnapshot, mutation: &RasterMutation) -> RasterSnapshot {
    let (forward, _messages) = vcs::apply_mutation(snapshot, mutation).expect("valid mutation");
    let mut restored = forward.clone();
    for back in mutation.inverse(snapshot).expect("valid retained mutation inverse fixture").into_iter().rev() {
        let (next, _messages) = vcs::apply_mutation(&restored, &back).expect("valid inverse mutation");
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(std::mem::replace(&mut restored, next));
        protocol::Mutation::retire_cold(back);
    }
    assert_eq!(&restored, snapshot, "inverse(base) must restore the pre-mutation snapshot for {mutation:?}");
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(restored);
    forward
}

/// ⚖️ One value per `RasterMutation` variant — the closed set the semantics/round-trip tests
/// iterate, mirroring `din16798`'s own `every_mutation()` fixture.
fn every_mutation() -> Vec<RasterMutation> {
    let image = semio_s_artifact_raster_raster_io::semio_image_from_png_bytes(ABC_ASSET_PNG).expect("fixture image decodes");
    let grant = semio_framework_value::RetainedCloneGrant {
        maximum_items: 1,
        maximum_copy_bytes: 4096,
        maximum_capacity_bytes: 4096,
        maximum_release_bytes: 4096,
        maximum_depth: 64,
    };
    let (asset, _) = semio_s_artifact_raster_raster_model::RasterImagePayload::from_owned(image, grant)
        .result
        .unwrap_or_else(|(error, _)| panic!("{error}"));
    vec![
        RasterMutation::ChangeLayerAdjustmentParameter(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_adjustment_parameter::ChangeLayerAdjustmentParameter {layer_id:"adjust-1".into(),parameter:"brightness".into(),expected:None,value:Some(semio_s_artifact_raster_raster_model::RasterAdjustmentValue::decimal(0.25))}),
        RasterMutation::CreateLayer(semio_s_artifact_raster_raster_mutations_layers::create_layer::mutation::CreateLayer { parent_id: None, index: 0, layer: Box::new(pixel_layer("l1", "Base")) }),
        RasterMutation::DeleteLayer(semio_s_artifact_raster_raster_mutations_layers::delete_layer::mutation::DeleteLayer { layer_id: "l1".into() }),
        RasterMutation::ReorderLayers(semio_s_artifact_raster_raster_mutations_layers::reorder_layers::mutation::ReorderLayers { layer_id: "l1".into(), parent_id: None, index: 0 }),
        RasterMutation::RenameLayer(semio_s_artifact_raster_raster_mutations_layers::rename_layer::mutation::RenameLayer { layer_id: "l1".into(), new_name: "Renamed".into() }),
        RasterMutation::ChangeLayerLocked(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_locked::ChangeLayerLocked {layer_id:"l1".into(),expected:false,locked:true}),
        RasterMutation::ChangeLayerVisible(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_visible::mutation::ChangeLayerVisible { layer_id: "l1".into(), new_visible: false }),
        RasterMutation::ChangeLayerOpacity(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_opacity::mutation::ChangeLayerOpacity { layer_id: "l1".into(), new_opacity: 0.4 }),
        RasterMutation::ChangeLayerBlendMode(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_blend_mode::mutation::ChangeLayerBlendMode { layer_id: "l1".into(), new_blend_mode: "multiply".parse().unwrap() }),
        RasterMutation::MoveLayer(semio_s_artifact_raster_raster_mutations_layers::move_layer::mutation::MoveLayer { layer_id: "l1".into(), new_x: 10.0, new_y: 20.0 }),
        RasterMutation::ResizeLayer(semio_s_artifact_raster_raster_mutations_layers::resize_layer::mutation::ResizeLayer { layer_id: "l1".into(), new_width: 256, new_height: 256 }),
        RasterMutation::ChangeLayerAdjustmentKind(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_adjustment_kind::mutation::ChangeLayerAdjustmentKind { layer_id: "adjust-1".into(), new_adjustment_kind: "curves".into(), params: None }),
        RasterMutation::AddLayerAsset(semio_s_artifact_raster_raster_mutations_pixels::add_layer_asset::mutation::AddLayerAsset { asset_id: "asset-1".into(), asset }),
        RasterMutation::RemoveLayerAsset(semio_s_artifact_raster_raster_mutations_pixels::remove_layer_asset::mutation::RemoveLayerAsset { asset_id: "asset-1".into() }),
        RasterMutation::ChangeLayerTransform(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_transform::ChangeLayerTransform {layer_id:"l1".into(),expected:RasterTransform::default(),transform:RasterTransform {x:3.0,y:-2.0,a:2.0,b:1.0,c:-2.0,d:1.0}}),
        RasterMutation::ChangeLayerMask(semio_s_artifact_raster_raster_mutations_pixels::change_layer_mask::ChangeLayerMask { layer_id: "l1".into(), expected: None, mask: Some(RasterLayerMask { enabled: true, linked: false, invert: true, width: None, height: None, image_key: None, transform: RasterTransform::default() }) }),
        RasterMutation::ChangeLayerPixels(semio_s_artifact_raster_raster_mutations_pixels::change_layer_pixels::ChangeLayerPixels { layer_id: "l1".into(), expected_image_key: None, content: semio_s_artifact_raster_raster_model::RasterPixelContent { image_key: None, width: Some(256), height: Some(256) }, transform: None }),
        semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::paint_stroke("l1", "pixels", "brush", semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::RasterBrush { pressure_size: false, pressure_opacity: false, size: 4.0, hardness: 0.5, opacity: 1.0, color: vec![1.0, 0.0, 0.0, 1.0] }, vec![semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::RasterStrokePoint { pressure: 255, x: 2.0, y: 2.0 }, semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::RasterStrokePoint { pressure: 255, x: 9.5, y: 6.0 }]),
        semio_s_artifact_raster_raster_mutations_pixels::fill_region::fill_region("l1", "pixels", semio_s_artifact_raster_raster_mutations_pixels::fill_region::RasterSeed { x: 3, y: 2 }, 24, [0.0, 0.5, 1.0, 1.0]),
        semio_s_artifact_raster_raster_mutations_pixels::apply_filter::apply_filter("l1", "blur", semio_s_artifact_raster_raster_mutations_pixels::apply_filter::amount_params(2.0)),
        semio_s_artifact_raster_raster_mutations_pixels::transform_image::rotate_image("l1", true),
        semio_s_artifact_raster_raster_mutations_pixels::fill_selection::fill_selection("l1", "pixels", [0.0, 0.5, 1.0, 1.0]),
        RasterMutation::WritePixelRegion(semio_s_artifact_raster_raster_mutations_pixels::write_pixel_region::WritePixelRegion {
            layer_id: "l1".into(),
            target: "pixels".into(),
            x: 0,
            y: 0,
            width: 1,
            height: 1,
            samples: vec![1, 2, 3, 255],
            runs: Vec::new(),
        }),
        RasterMutation::ChangeCanvas(semio_s_artifact_raster_raster_mutations_layer_props::change_canvas::ChangeCanvas { expected: Default::default(), canvas: semio_s_artifact_raster_raster_model::RasterCanvas::centered(64, 32) }),
        RasterMutation::ChangeGuides(semio_s_artifact_raster_raster_mutations_layer_props::change_guides::ChangeGuides { expected: Vec::new(), guides: vec![semio_s_artifact_raster_raster_model::RasterGuide { axis: semio_s_artifact_raster_raster_model::RasterGuideAxis::Vertical, position: 4.5 }] }),
        RasterMutation::ChangeLayerClipping(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_clipping::ChangeLayerClipping { layer_id: "l1".into(), clipping: true }),
        RasterMutation::ChangeLayerContent(semio_s_artifact_raster_raster_mutations_pixels::change_layer_content::ChangeLayerContent { layer_id: "l1".into(), expected_image_key: None, content: None, pixels: semio_s_artifact_raster_raster_model::RasterPixelContent { image_key: None, width: Some(512), height: Some(512) }, transform: None }),
        RasterMutation::UngroupLayer(semio_s_artifact_raster_raster_mutations_layers::ungroup_layer::UngroupLayer { layer_id: "group-1".into() }),
        RasterMutation::GradientFill(semio_s_artifact_raster_raster_mutations_pixels::gradient_fill::GradientFill { layer_id: "l1".into(), target: "pixels".into(), gradient: semio_s_artifact_raster_raster_mutations_pixels::gradient_fill::RasterGradient { shape: "linear".into(), start: [0, 0], end: [8, 0], stops: vec![semio_s_artifact_raster_raster_mutations_pixels::gradient_fill::RasterGradientStop { at: 0, color: vec![0, 0, 0, 255] }, semio_s_artifact_raster_raster_mutations_pixels::gradient_fill::RasterGradientStop { at: 65536, color: vec![255, 255, 255, 255] }], dither: false, opacity: 255 }, selection: None }),
        RasterMutation::RetouchStroke(semio_s_artifact_raster_raster_mutations_pixels::retouch_stroke::RetouchStroke { layer_id: "l1".into(), retouch: semio_s_artifact_raster_raster_mutations_pixels::retouch_stroke::RasterRetouch { kind: "dodge".into(), offset: [0, 0], range: "all".into() }, stroke: semio_s_artifact_raster_raster_mutations_pixels::retouch_stroke::RasterRetouchPath { points: vec![[64, 32]], size: 16384, hardness: 255, strength: 255 }, selection: None }),
        RasterMutation::ChangeLayerAlphaLocked(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_alpha_locked::ChangeLayerAlphaLocked { layer_id: "l1".into(), alpha_locked: true }),
        RasterMutation::EraseSimilar(semio_s_artifact_raster_raster_mutations_pixels::erase_similar::EraseSimilar { layer_id: "l1".into(), target: "pixels".into(), seed: semio_s_artifact_raster_raster_mutations_pixels::fill_region::RasterSeed { x: 0, y: 0 }, tolerance: 32, contiguous: true, selection: None }),
        RasterMutation::ChangeLayerStyle(semio_s_artifact_raster_raster_mutations_pixels::change_layer_style::ChangeLayerStyle { layer_id: "l1".into(), style: Some(semio_s_artifact_raster_raster_model::LayerStyle { drop_shadow: Some(Default::default()), ..Default::default() }) }),
    ]
}

#[semio_framework_async_macros::async_test]
async fn every_variant_registers_an_approved_semantic_descriptor() {
    let mutations = every_mutation();
    assert_eq!(<RasterMutation as protocol::SemanticMutation<RasterSnapshot>>::kinds().len(), mutations.len(), "kinds() must register exactly one descriptor per dispatch variant");
    for mutation in mutations {
        let descriptor = protocol::SemanticMutation::semantics(&mutation);
        assert!(protocol::is_approved_verb(descriptor.verb), "unapproved verb {:?} on {mutation:?}", descriptor.verb);
        protocol::Mutation::retire_cold(mutation);
    }
}

fn populated_base() -> RasterSnapshot {
    let mut base = empty_raster_snapshot();
    base.layers.push(pixel_layer("l1", "Base"));
    base.layers.push(RasterLayerNode::Adjustment {
        id: "adjust-1".into(),
        name: "Curves".into(),
        visible: true, locked: false, clipping: false,
        opacity: 1.0,
        blend_mode: Default::default(),
        transform: RasterTransform::default(),
        adjustment_kind: "brightnessContrast".into(),
        params: RasterOwnedMap::new(),
    });
    base.layers.push(RasterLayerNode::Group { id: "group-1".into(), name: "Group".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, children: vec![pixel_layer("l2", "Nested")], style: None });
    let seed_asset = RasterImageAsset { mime: "image/png".into(), data: SEED_ASSET_PNG.to_vec() };
    base.assets.insert("asset-1".into(), semio_s_artifact_raster_raster_io::mint_raster_asset_child("asset-1", &seed_asset)).expect("bounded fixture operation succeeds");
    base
}

#[semio_framework_async_macros::async_test]
async fn unbound_pixel_and_mask_writes_restore_absent_asset() {
    let corpus:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let target=case["target"].as_str().unwrap();let samples=semio_framework_value::bytes::decode_base64(case["samples"].as_str().unwrap()).unwrap();
        let mut base=empty_raster_snapshot();let mut layer=pixel_layer("l1","Base");
        if let RasterLayerNode::Pixel{width,height,mask,..}=&mut layer{*width=Some(2);*height=Some(2);if target=="mask"{*mask=Some(RasterLayerMask{enabled:true,linked:false,invert:false,width:Some(2),height:Some(2),image_key:None,transform:RasterTransform::default()});}}
        base.layers.push(layer);
        let mutation=RasterMutation::WritePixelRegion(semio_s_artifact_raster_raster_mutations_pixels::write_pixel_region::WritePixelRegion{layer_id:"l1".into(),target:target.into(),x:0,y:0,width:1,height:1,samples,runs:Vec::new()});
        let inverse=mutation.inverse(&base).unwrap();assert_eq!(inverse.len(),2);assert!(matches!(&inverse[1],RasterMutation::RemoveLayerAsset(_)));assert!(match target{"pixels"=>matches!(&inverse[0],RasterMutation::ChangeLayerPixels(_)),"mask"=>matches!(&inverse[0],RasterMutation::ChangeLayerMask(_)),_=>false});for step in inverse{protocol::Mutation::retire_cold(step);}
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(round_trip(&base,&mutation));protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation,&base).await;
        protocol::Mutation::retire_cold(mutation);semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(base);
    }
}

#[semio_framework_async_macros::async_test]
async fn every_variant_round_trips_via_inverse() {
    let base = populated_base();
    for mutation in every_mutation() {
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(round_trip(&base, &mutation));
        protocol::Mutation::retire_cold(mutation);
    }
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(base);
}

/// 📱️ Every applied variant's concrete inverse sums to exactly the negative of its forward diff on the populated document.
#[semio_framework_async_macros::async_test]
async fn every_applied_variant_inverse_sums_to_the_negative_diff() {
    let base = populated_base();
    for mutation in every_mutation() {
        let (diff, messages) = mutation.diff(&base).into_parts();
        protocol::MutationDiff::retire_cold(diff);
        if !messages.iter().any(|message| matches!(message.level, semio_framework_diagnostic::Severity::Error | semio_framework_diagnostic::Severity::Fatal)) {
            protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &base).await;
        }
        protocol::Mutation::retire_cold(mutation);
    }
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(base);
}

#[semio_framework_async_macros::async_test]
async fn add_remove_layer_round_trip() {
    let snapshot = empty_raster_snapshot();
    let added = round_trip(&snapshot, &RasterMutation::CreateLayer(semio_s_artifact_raster_raster_mutations_layers::create_layer::mutation::CreateLayer { parent_id: None, index: 0, layer: Box::new(pixel_layer("l1", "Base")) }));
    assert_eq!(added.layers.len(), 1);
    let removed = round_trip(&added, &RasterMutation::DeleteLayer(semio_s_artifact_raster_raster_mutations_layers::delete_layer::mutation::DeleteLayer { layer_id: "l1".into() }));
    assert!(removed.layers.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn rename_and_change_layer_visible_round_trip() {
    let snapshot = empty_raster_snapshot();
    let added = round_trip(&snapshot, &RasterMutation::CreateLayer(semio_s_artifact_raster_raster_mutations_layers::create_layer::mutation::CreateLayer { parent_id: None, index: 0, layer: Box::new(pixel_layer("l1", "Base")) }));
    let renamed = round_trip(&added, &RasterMutation::RenameLayer(semio_s_artifact_raster_raster_mutations_layers::rename_layer::mutation::RenameLayer { layer_id: "l1".into(), new_name: "Renamed".into() }));
    assert_eq!(layer_name(&renamed.layers[0]), "Renamed");
    let hidden = round_trip(&renamed, &RasterMutation::ChangeLayerVisible(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_visible::mutation::ChangeLayerVisible { layer_id: "l1".into(), new_visible: false }));
    assert!(!layer_visible(&hidden.layers[0]));
}

#[semio_framework_async_macros::async_test]
async fn reorder_layer_into_group_round_trip() {
    let mut snapshot = empty_raster_snapshot();
    snapshot.layers.push(RasterLayerNode::Group { id: "g1".into(), name: "Group".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, children: Vec::new(), style: None });
    snapshot.layers.push(pixel_layer("l1", "Base"));
    let moved = round_trip(&snapshot, &RasterMutation::ReorderLayers(semio_s_artifact_raster_raster_mutations_layers::reorder_layers::mutation::ReorderLayers { layer_id: "l1".into(), parent_id: Some("g1".into()), index: 0 }));
    let RasterLayerNode::Group { children, .. } = &moved.layers[0] else { panic!("expected group") };
    assert_eq!(children.len(), 1);
    assert_eq!(semio_s_artifact_raster_raster_model::layer_node_id(&children[0]), "l1");
}

#[semio_framework_async_macros::async_test]
async fn resize_layer_is_a_graceful_no_op_on_a_group() {
    let mut snapshot = empty_raster_snapshot();
    snapshot.layers.push(RasterLayerNode::Group { id: "g1".into(), name: "Group".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, children: Vec::new(), style: None });
    let mutation = RasterMutation::ResizeLayer(semio_s_artifact_raster_raster_mutations_layers::resize_layer::mutation::ResizeLayer { layer_id: "g1".into(), new_width: 10, new_height: 10 });
    let outcome = mutation.diff(&snapshot);
    assert_eq!(outcome.diff(), &RasterDiff::default());
    assert_eq!(outcome.worst_level(), Some(semio_framework_diagnostic::Severity::Error));
    assert!(mutation.inverse(&snapshot).expect("valid retained mutation inverse fixture").is_empty());
}

#[semio_framework_async_macros::async_test]
async fn store_applies_layer_create() {
    let mut store = RasterStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(create_document_envelope(RASTER_DOCUMENT_SCHEMA, "raster", empty_raster_snapshot(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("valid artifact store fixture");
    store.install_document_store_owners_exact(semio_s_artifact_raster_raster_host::raster_document_store_owners().expect("the Raster owner catalog funds")).map_err(|(error, _)| error).expect("the Raster owner catalog installs on a fresh store");
    store.dispatch(ArtifactCommand::Apply { mutations: vec![RasterMutation::CreateLayer(semio_s_artifact_raster_raster_mutations_layers::create_layer::mutation::CreateLayer { parent_id: None, index: 0, layer: Box::new(pixel_layer("l1", "Base")) })], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("apply");
    assert_eq!(store.snapshot().expect("snapshot").layers.len(), 1);
    semio_os_store_test_support::close_plain_test_store(&mut store);
}

//#region 🔖️OpText
fn representative_raster_document() -> RasterSnapshot {
    let mut assets = RasterOwnedMap::new();
    assets.insert("asset-1".into(), semio_s_artifact_raster_raster_model::image_asset_child_handle("asset-1", &RasterImageAsset { mime: "image/png".into(), data: b"abc".to_vec() })).expect("bounded fixture operation succeeds");
    let mut params = RasterOwnedMap::new();
    params.insert("brightness".into(), semio_framework_value::DslValue::float(0.06)).expect("bounded fixture operation succeeds");
    params.insert("label".into(), semio_framework_value::DslValue::String("Warm \"Curve\"".to_string())).expect("bounded fixture operation succeeds");
    params.insert("enabled".into(), semio_framework_value::DslValue::Bool(true)).expect("bounded fixture operation succeeds");
    params.insert("fallback".into(), semio_framework_value::DslValue::Null).expect("bounded fixture operation succeeds");
    params
        .insert(
            "curves".into(),
            semio_framework_value::DslValue::Array(vec![
                semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::float(0.0), semio_framework_value::DslValue::float(0.0)]),
                semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::float(0.25), semio_framework_value::DslValue::float(0.2)]),
                semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::float(1.0), semio_framework_value::DslValue::float(1.0)]),
            ]),
        )
        .expect("bounded fixture operation succeeds");
    params.insert("nested".into(), semio_framework_value::DslValue::Object(vec![("inner".to_string(), semio_framework_value::DslValue::float(1.5))])).expect("bounded fixture operation succeeds");
    RasterSnapshot {
        schema: RASTER_DOCUMENT_SCHEMA.into(),
        id: "doc-1".into(),
        title: Some("Representative \"Doc\"".into()),
        canvas: Default::default(),
        guides: Vec::new(),
        assets,
        layers: vec![
            RasterLayerNode::Pixel {
                id: "pixel-1".into(),
                name: "Pixel One".into(),
                visible: true, locked: false, clipping: false, alpha_locked: false,
                opacity: 1.0,
                blend_mode: Default::default(),
                transform: RasterTransform::default(),
                mask: Some(RasterLayerMask { enabled: true, linked: false, invert: true, width: Some(64), height: None, image_key:Some("asset-1".into()), transform:RasterTransform {x:-4.0,y:2.0,..RasterTransform::default()} }),
                width: Some(256),
                height: Some(256),
                image_key: Some("asset-1".into()),
                content: None,
                style: None,
            },
            RasterLayerNode::Group {
                id: "group-1".into(),
                name: "Group / Nested".into(),
                visible: false, locked: false, clipping: false,
                opacity: 0.5,
                blend_mode: "screen".parse().unwrap(),
                transform: RasterTransform {x:1.0,y:-2.0,a:1.5,b:0.25,c:-0.5,d:0.75},
                mask: None,
                children: vec![
                    RasterLayerNode::Pixel {
                        id: "pixel-2".into(),
                        name: "Child Pixel".into(),
                        visible: true, locked: false, clipping: false, alpha_locked: false,
                        opacity: 0.75,
                        blend_mode: "multiply".parse().unwrap(),
                        transform: RasterTransform::default(),
                        mask: None,
                        width: None,
                        height: None,
                        image_key: None,
                        content: None,
                        style: None,
                    },
                    RasterLayerNode::Group { id: "group-2".into(), name: "Nested Group".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, children: Vec::new(), style: None },
                ],
                style: None,
            },
            RasterLayerNode::Adjustment { id: "adjust-1".into(), name: "Curves & Co".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), adjustment_kind: "curves".into(), params },
        ],
    }
}

#[semio_framework_async_macros::async_test]
async fn raster_op_text_round_trips_every_variant() {
    for mutation in every_mutation() {
        semio_os_store_test_support::assert_op_line_round_trip_cold(&mutation, protocol::Mutation::retire_cold);
        protocol::Mutation::retire_cold(mutation);
    }
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(representative_raster_document());
}
//#endregion 🔖️OpText

//#region 🧪️MutationLaws
/// 🔗️ Shared law helpers from `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧪️test/🦀️kit.rs`,
/// exercised against three structurally distinct kinds: `create-layer` (id-keyed collection
/// insert), `change-layer-opacity` (typical `f32` scalar), and `reorder-layers` (tree
/// reposition).
#[semio_framework_async_macros::async_test]
async fn create_layer_satisfies_the_inverse_and_absorb_laws() {
    let base = empty_raster_snapshot();
    let mutation = RasterMutation::CreateLayer(semio_s_artifact_raster_raster_mutations_layers::create_layer::mutation::CreateLayer { parent_id: None, index: 0, layer: Box::new(pixel_layer("l1", "Base")) });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &mutation).await;
    let d1 = mutation.diff(&base).diff().clone();
    let d2 = RasterMutation::CreateLayer(semio_s_artifact_raster_raster_mutations_layers::create_layer::mutation::CreateLayer { parent_id: None, index: 1, layer: Box::new(pixel_layer("l2", "Second")) }).diff(&base).diff().clone();
    protocol::os_spr::protocol_laws::assert_mutation_diff_absorb_law(&base, d1, d2).await;
}

#[semio_framework_async_macros::async_test]
async fn change_layer_opacity_satisfies_the_inverse_and_absorb_laws() {
    let mut base = empty_raster_snapshot();
    base.layers.push(pixel_layer("l1", "Base"));
    let mutation = RasterMutation::ChangeLayerOpacity(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_opacity::mutation::ChangeLayerOpacity { layer_id: "l1".into(), new_opacity: 0.4 });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &mutation).await;
    let d1 = mutation.diff(&base).diff().clone();
    let d2 = RasterMutation::ChangeLayerVisible(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_visible::mutation::ChangeLayerVisible { layer_id: "l1".into(), new_visible: false }).diff(&base).diff().clone();
    protocol::os_spr::protocol_laws::assert_mutation_diff_absorb_law(&base, d1, d2).await;
}

#[semio_framework_async_macros::async_test]
async fn reorder_layers_satisfies_the_inverse_and_absorb_laws() {
    let mut base = empty_raster_snapshot();
    base.layers.push(pixel_layer("l1", "Base"));
    base.layers.push(pixel_layer("l2", "Second"));
    let mutation = RasterMutation::ReorderLayers(semio_s_artifact_raster_raster_mutations_layers::reorder_layers::mutation::ReorderLayers { layer_id: "l1".into(), parent_id: None, index: 1 });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &mutation).await;
    let d1 = mutation.diff(&base).diff().clone();
    let d2 = RasterMutation::DeleteLayer(semio_s_artifact_raster_raster_mutations_layers::delete_layer::mutation::DeleteLayer { layer_id: "l2".into() }).diff(&base).diff().clone();
    protocol::os_spr::protocol_laws::assert_mutation_diff_absorb_law(&base, d1, d2).await;
}
//#endregion 🧪️MutationLaws

//#region 🧪️OutcomeLaws
/// 🆓️ `📋️contract-freeze.md` §C2 laws, per verb family: `assert_missing_target_is_error`/
/// `assert_fatal_never_applies` below, `assert_outcome_policy_matrix` cases further down (delete,
/// rename, create).
#[semio_framework_async_macros::async_test]
async fn delete_missing_layer_is_a_target_missing_error() {
    let base = empty_raster_snapshot();
    protocol::os_spr::protocol_laws::assert_missing_target_is_error(&base, &RasterMutation::DeleteLayer(semio_s_artifact_raster_raster_mutations_layers::delete_layer::mutation::DeleteLayer { layer_id: "does-not-exist".into() })).await;
}

#[semio_framework_async_macros::async_test]
async fn rename_missing_layer_is_a_target_missing_error() {
    let base = empty_raster_snapshot();
    protocol::os_spr::protocol_laws::assert_missing_target_is_error(&base, &RasterMutation::RenameLayer(semio_s_artifact_raster_raster_mutations_layers::rename_layer::mutation::RenameLayer { layer_id: "does-not-exist".into(), new_name: "New".into() })).await;
}

#[semio_framework_async_macros::async_test]
async fn create_layer_duplicate_id_never_applies() {
    let mut base = empty_raster_snapshot();
    base.layers.push(pixel_layer("l1", "Base"));
    let duplicate = RasterMutation::CreateLayer(semio_s_artifact_raster_raster_mutations_layers::create_layer::mutation::CreateLayer { parent_id: None, index: 0, layer: Box::new(pixel_layer("l1", "Base")) });
    protocol::os_spr::protocol_laws::assert_fatal_never_applies(&duplicate.diff(&base)).await;
}

#[semio_framework_async_macros::async_test]
async fn delete_layer_outcome_obeys_the_policy_matrix() {
    let mut base = empty_raster_snapshot();
    base.layers.push(pixel_layer("l1", "Base"));
    protocol::os_spr::protocol_laws::assert_outcome_policy_matrix(&base, &RasterMutation::DeleteLayer(semio_s_artifact_raster_raster_mutations_layers::delete_layer::mutation::DeleteLayer { layer_id: "l1".into() })).await;
}

#[semio_framework_async_macros::async_test]
async fn rename_layer_outcome_obeys_the_policy_matrix() {
    let mut base = empty_raster_snapshot();
    base.layers.push(pixel_layer("l1", "Base"));
    protocol::os_spr::protocol_laws::assert_outcome_policy_matrix(&base, &RasterMutation::RenameLayer(semio_s_artifact_raster_raster_mutations_layers::rename_layer::mutation::RenameLayer { layer_id: "l1".into(), new_name: "New".into() })).await;
}

#[semio_framework_async_macros::async_test]
async fn create_layer_outcome_obeys_the_policy_matrix() {
    let base = empty_raster_snapshot();
    let mutation = RasterMutation::CreateLayer(semio_s_artifact_raster_raster_mutations_layers::create_layer::mutation::CreateLayer { parent_id: None, index: 0, layer: Box::new(pixel_layer("l1", "Base")) });
    protocol::os_spr::protocol_laws::assert_outcome_policy_matrix(&base, &mutation).await;
}
//#endregion 🧪️OutcomeLaws

//#region 🧪️ColdRetirementLaws
/// 🎨️ Builds the demo carrier's own shape: one pixel layer plus an adjustment layer whose `params`
/// is a POPULATED `RasterOwnedMap`, the exact owner whose `Drop` is fail-closed.
fn adjustment_layer_with_params(id: &str) -> RasterLayerNode {
    let mut params = RasterOwnedMap::new();
    params.insert("brightness".into(), semio_framework_value::DslValue::float(0.12)).expect("first law parameter fits the owned map");
    params.insert("contrast".into(), semio_framework_value::DslValue::float(0.08)).expect("second law parameter fits the owned map");
    RasterLayerNode::Adjustment { id: id.into(), name: "Brighten".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), adjustment_kind: "brightnessContrast".into(), params }
}

/// 🧊️ A displaced replay projection MUST be retired, never dropped. The framework's history fold
/// walks `base → mid₁ → … → head` and throws every intermediate away through
/// `MutationDiff::retire_projection`, whose default is a bare drop; raster took that default, so the
/// first `undo` on any document carrying a populated `RasterOwnedMap` aborted the guest with
/// `unreachable` at `RasterOwnedMap`'s fail-closed destructor and every later dispatch in the whole
/// shell was refused (measured live 2026-09-20 on 🖨️raster's own bar, slice B3e).
#[test]
fn retire_projection_closes_every_owned_map_in_a_displaced_projection() {
    let mut projection = empty_raster_snapshot();
    projection.layers.push(pixel_layer("l1", "Backdrop"));
    projection.layers.push(adjustment_layer_with_params("brighten"));
    projection.layers.push(RasterLayerNode::Group {
        id: "grp".into(),
        name: "Nested".into(),
        visible: true, locked: false, clipping: false,
        opacity: 1.0,
        blend_mode: Default::default(),
        transform: RasterTransform::default(),
        mask: None,
        children: vec![adjustment_layer_with_params("nested-brighten")],
        style: None,
    });
    projection.assets.insert("seed".into(), semio_s_artifact_raster_raster_io::mint_raster_asset_child("seed", &RasterImageAsset { mime: "image/png".into(), data: SEED_ASSET_PNG.to_vec() })).expect("law asset fits the owned map");
    <semio_s_artifact_raster_raster_diff::RasterDiff as protocol::MutationDiff<RasterSnapshot>>::retire_projection(projection);
}

/// 🔀️ The same law one level up: a cold diff nobody will apply again owns the layers its `added` insertions carry,
/// each of which can hide a populated map.
#[test]
fn retire_cold_closes_every_owned_map_in_a_displaced_diff() {
    let sparse = semio_s_artifact_raster_raster_diff::diff_add_layer(None, 0, adjustment_layer_with_params("added-brighten"));
    <semio_s_artifact_raster_raster_diff::RasterDiff as protocol::MutationDiff<RasterSnapshot>>::retire_cold(sparse);
}

/// 🏪️ And one level below: the store cold-retires decoded arrivals, replay clones and rebased
/// inverses through `Mutation::retire_cold`, and `create-layer` is the one leaf carrying a subtree.
#[test]
fn retire_cold_closes_the_layer_a_create_layer_operation_owns() {
    let mutation = RasterMutation::CreateLayer(semio_s_artifact_raster_raster_mutations_layers::create_layer::mutation::CreateLayer { parent_id: None, index: 0, layer: Box::new(adjustment_layer_with_params("created-brighten")) });
    protocol::Mutation::retire_cold(mutation);
}
//#endregion 🧪️ColdRetirementLaws

//#region 🧪️WholeDocumentJsonRoutes
/// 🌉️ Play-grid follow-up (ticket 26/09/19/SEMIO-TECH-PLAY-GRID-WITH-EVERY-APP): the cross-language
/// oracle bridge takes a WHOLE committed before-document and answers with the WHOLE applied
/// document, and every real raster document is populated — an asset pool plus an adjustment's
/// `params`. Both halves used to fail closed on `RasterOwnedMap`: the projection refused a populated
/// map outright, and the bridge's own decoded/applied/inverted documents reached the map's
/// fail-closed `Drop` on the way out of the frame.
#[test]
fn mutation_json_bridge_applies_and_inverts_a_populated_before_document() {
    let mut before = empty_raster_snapshot();
    before.id = "bridge-populated".into();
    before.layers.push(pixel_layer("sketch", "Sketch"));
    before.layers.push(adjustment_layer_with_params("brighten"));
    before.assets.insert("seed".into(), semio_s_artifact_raster_raster_io::mint_raster_asset_child("seed", &RasterImageAsset { mime: "image/png".into(), data: SEED_ASSET_PNG.to_vec() })).expect("one bridge asset fits the owned map");
    let before_json = semio_framework_pack_json::to_string(&semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&before)));
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(before);
    assert!(before_json.contains("\"brightness\""), "the whole-document projection carries the adjustment params: {before_json}");
    assert!(before_json.contains("\"seed\""), "the whole-document projection carries the asset pool: {before_json}");

    const RENAME: &str = r#"{"mutation":"renameLayer","layerId":"sketch","newName":"Final Linework"}"#;
    let applied = apply_raster_mutation_json(&before_json, RENAME).expect("the bridge applies over a populated before-document");
    assert!(applied.contains("Final Linework"), "the applied answer carries the rename: {applied}");
    assert!(applied.contains("\"brightness\"") && applied.contains("\"seed\""), "the applied answer keeps both populated maps: {applied}");
    let inverted = undo_raster_mutation_json(&before_json, RENAME).expect("the bridge walks the inverse over a populated before-document");
    assert!(inverted.contains("\"Sketch\""), "the metamorphic half restores the prior name: {inverted}");
}

/// 🧹 An unavailable detached asset owner returns its refusal after retiring the decoded document.
#[test]
fn mutation_json_inverse_retires_on_detached_asset_refusal() {
    let mut before = empty_raster_snapshot();
    before.assets.insert("seed".into(), semio_s_artifact_raster_raster_io::mint_raster_asset_child("seed", &RasterImageAsset { mime: "image/png".into(), data: SEED_ASSET_PNG.to_vec() })).expect("asset fits");
    let before_json = semio_framework_pack_json::to_string(&semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&before)));
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(before);
    let mutation = r#"{"mutation":"removeLayerAsset","assetId":"seed"}"#;
    let error = undo_raster_mutation_json(&before_json, mutation).expect_err("detached owner is refused");
    assert!(error.contains("raster.asset-owner-unavailable"), "{error}");
}

/// 📤️ The same whole-document law on the `s.stdio.json` export serializer, which hands the snapshot
/// to stdio's own JSON writer through this artifact's `ToValue` — a populated document is the only
/// interesting one to export.
#[test]
fn json_export_serializes_a_populated_document() {
    let mut document = empty_raster_snapshot();
    document.id = "json-export-populated".into();
    document.layers.push(adjustment_layer_with_params("brighten"));
    document.assets.insert("seed".into(), semio_s_artifact_raster_raster_io::mint_raster_asset_child("seed", &RasterImageAsset { mime: "image/png".into(), data: SEED_ASSET_PNG.to_vec() })).expect("one export asset fits the owned map");
    let bytes = semio_s_artifact_raster_raster_io_formats::export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(&document).expect("a populated raster document exports as json");
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
    let text = String::from_utf8(bytes).expect("json export is utf-8");
    assert!(text.contains("\"brightness\""), "the export carries the adjustment params: {text}");
    assert!(text.contains("\"seed\""), "the export carries the asset pool: {text}");
    assert!(text.contains("\"childId\""), "each exported asset projects its composed child handle: {text}");
}
//#endregion 🧪️WholeDocumentJsonRoutes

/// ➖️ Ordered-collection law on a MIDDLE row: deleting or moving the middle layer inverts to its original index.
#[semio_framework_async_macros::async_test]
async fn deleting_or_moving_a_middle_layer_inverts_at_its_original_index() {
    let mut base = empty_raster_snapshot();
    for (id, name) in [("a", "A"), ("b", "B"), ("c", "C")] {
        base.layers.push(pixel_layer(id, name));
    }
    let delete = RasterMutation::DeleteLayer(semio_s_artifact_raster_raster_mutations_layers::delete_layer::mutation::DeleteLayer { layer_id: "b".into() });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&delete, &base).await;
    let reorder = RasterMutation::ReorderLayers(semio_s_artifact_raster_raster_mutations_layers::reorder_layers::mutation::ReorderLayers { layer_id: "b".into(), parent_id: None, index: 0 });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&reorder, &base).await;
    let insert = RasterMutation::CreateLayer(semio_s_artifact_raster_raster_mutations_layers::create_layer::mutation::CreateLayer { parent_id: None, index: 1, layer: Box::new(pixel_layer("n", "N")) });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&insert, &base).await;
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(base);
}
