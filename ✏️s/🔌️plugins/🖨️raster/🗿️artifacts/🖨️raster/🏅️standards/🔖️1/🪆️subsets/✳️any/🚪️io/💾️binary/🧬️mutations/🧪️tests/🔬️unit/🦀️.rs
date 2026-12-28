pub mod retirement {
    use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;

    pub fn retire_raster_snapshot(snapshot: RasterSnapshot) {
        semio_s_artifact_raster_raster_model::retire_raster_value_cold(snapshot);
    }
}

use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_mutations::binary::*;
use semio_s_artifact_raster_raster_mutations_pixels::{add_layer_asset, remove_layer_asset};
use semio_s_artifact_raster_raster_mutations_layers::{create_layer, delete_layer, move_layer, rename_layer, reorder_layers, resize_layer};
use semio_s_artifact_raster_raster_mutations_layer_props::{change_layer_adjustment_kind, change_layer_blend_mode, change_layer_opacity, change_layer_visible};
use semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_document;
use semio_s_artifact_raster_raster_model::{RasterImagePayload, SemioImageSnapshot, RasterLayerNode, RasterOwnedMap, RasterOwnedMapInsert, RasterTransform, RASTER_DOCUMENT_SCHEMA};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_host::{raster_document_store_owners, RasterOneItemApply};
use semio_s_artifact_raster_raster_host_retirement_bounds::RASTER_MAXIMUM_NESTED_DEPTH;
use semio_s_artifact_raster_raster_model::retire_raster_value_cold;

/// ⛽️ The step grant every retained candidate law drives under: ample items and credits for a bounded apply.
const RASTER_TEST_FUEL: u64 = 64;

fn raster_test_wallet() -> semio_framework_value::retained_clone::RetainedCloneGrant {
    semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 }
}

fn with_raster_effect<T>(grant: semio_framework_value::RetainedCloneGrant, run: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> T) -> T {
    let mut turn = semio_framework_job::OriginalRetirementPump::new().turn(RASTER_TEST_FUEL, u64::MAX, semio_framework_job::default_now_us, grant).unwrap();
    turn.with_effect(run).unwrap().expect("funded Raster law turn").0
}

fn raster_fixture_payload(image: SemioImageSnapshot) -> RasterImagePayload {
    RasterImagePayload::from_owned(image, raster_test_wallet()).result.unwrap_or_else(|(error, _)| panic!("{error}")).0
}

#[semio_framework_async_macros::async_test]
async fn op_binary_round_trips_and_agrees_with_text() {
    let document = empty_raster_document();
    let operation = RasterMutation::CreateLayer(create_layer::mutation::CreateLayer {
        parent_id: None,
        index: document.layers.len(),
        layer: Box::new(RasterLayerNode::Pixel {
            id: "op-binary-test".into(),
            name: "Op Binary Test".into(),
            visible: true, locked: false, clipping: false, alpha_locked: false,
            opacity: 1.0,
            blend_mode: Default::default(),
            transform: RasterTransform::default(),
            mask: None,
            width: Some(64),
            height: Some(64),
            image_key: None,
            content: None,
            style: None,
        }),
    });
    semio_os_store_test_support::assert_op_text_binary_equivalence(&operation);
    let bytes = encode_op(&operation).await.expect("encode");
    assert_eq!(decode_op(&bytes).await.expect("decode"), operation);
}

#[semio_framework_async_macros::async_test]
async fn raster_document_text_round_trips_store_with_applied_operation() {
    use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;

    let envelope = store::os_store::document_materialize::create_document_envelope::<RasterSnapshot, RasterMutation>(RASTER_DOCUMENT_SCHEMA, "doc-text-test", empty_raster_document(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut store = store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("valid artifact store fixture");
    store.install_document_store_owners_exact(raster_document_store_owners().expect("the Raster owner catalog funds")).map_err(|(error, _)| error).expect("the Raster owner catalog installs on a fresh store");
    store
        .dispatch(store::os_store::store_schema::ArtifactCommand::Apply {
            mutations: vec![RasterMutation::CreateLayer(create_layer::mutation::CreateLayer {
                parent_id: None,
                index: 1,
                layer: Box::new(RasterLayerNode::Adjustment {
                    id: "adjust-text".into(),
                    name: "Levels".into(),
                    visible: true, locked: false, clipping: false,
                    opacity: 1.0,
                    blend_mode: Default::default(),
                    transform: RasterTransform::default(),
                    adjustment_kind: "levels".into(),
                    params: RasterOwnedMap::new(),
                }),
            })],
            transaction: None,
        }, &mut semio_plugin::artifact_app_laws::fixture_identity())
        .await
        .expect("apply");
    semio_os_store_test_support::assert_document_text_round_trip(&store).await;
    semio_os_store_test_support::assert_document_pack_round_trip(&store).await;
    semio_os_store_test_support::close_plain_test_store(&mut store);
}

/// ▶️ Drives one mutation the way the interactive document lane does (`RasterOneItemApply` over its
/// retained candidate) and hands back the published post snapshot.
fn drive_raster_candidate(base: &RasterSnapshot, operation: &RasterMutation, operation_id: u64) -> RasterSnapshot {
    let operation_id = semio_framework_job::OperationId(operation_id);
    let generation = semio_framework_job::Generation(1);
    let mut apply = RasterOneItemApply::new();
    for _ in 0..200_000 {
        let (post, _receipt) = with_raster_effect(raster_test_wallet(), |effect| apply.advance(base, operation, operation_id, generation, effect)).expect("retained Raster apply");
        if let Some(post) = post {
            assert!(apply.terminal_is_empty(), "a published candidate has retired every displaced owner");
            if let Some(inverse)=post.inverse{retire_raster_value_cold(inverse);}
            return post.snapshot;
        }
    }
    panic!("retained Raster apply did not reach a bounded terminal")
}

#[test]
fn raster_owned_map_removal_returns_exact_pair_and_populated_drop_refuses() {
    let mut map = RasterOwnedMap::new();
    let key = String::from("exact-key");
    let key_pointer = key.as_ptr();
    map.insert(key, 7_u8).expect("one exact map entry");
    let mut removed = map.remove_entry("exact-key").expect("pair-returning removal");
    let (removed_key, removed_value) = removed.take();
    assert_eq!(removed_key.as_ptr(), key_pointer);
    assert_eq!(removed_value, 7);
    drop(removed_key);
    while let Some(page) = map.take_empty_page_backing() {
        page.release();
    }
    drop(map);

    let result = std::panic::catch_unwind(|| {
        let mut populated = RasterOwnedMap::new();
        populated.insert(String::from("must-retire"), 9_u8).expect("one populated page");
        drop(populated);
    });
    assert!(result.is_err(), "populated Raster map ordinary Drop must fail closed");
}

#[test]
fn retained_mask_keys_and_transforms_survive_clone_and_bounded_retirement() {
    let fixture:serde_json::Value=serde_json::from_str(runtime_fixture_text("../../../../../🧪️tests/🧫️fixtures/🔬️contract/🎭️mask/🔣️.json")).unwrap();
    for (index,case) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let mask:semio_s_artifact_raster_raster_model::RasterLayerMask=semio_framework_pack_json::from_json_str(&case["mask"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut base=empty_raster_document();
        let id=semio_s_artifact_raster_raster_model::layer_node_id(&base.layers[0]).to_owned();
        if let RasterLayerNode::Pixel {mask:target,..}=&mut base.layers[0] {*target=Some(mask.clone());}
        let children=std::mem::take(&mut base.layers);
        base.layers.push(RasterLayerNode::Group {id:"masked-group".into(),name:"Masked Group".into(),visible:true, locked: false, clipping: false,opacity:1.0,blend_mode:Default::default(),transform:RasterTransform::default(),mask:Some(mask.clone()),children, style: None});
        let operation=RasterMutation::RenameLayer(rename_layer::RenameLayer {layer_id:id,new_name:"Renamed".into()});
        let candidate=drive_raster_candidate(&base,&operation,700+index as u64);
        let RasterLayerNode::Group {mask:group_mask,children,..}=&candidate.layers[0] else {panic!("group missing")};
        assert_eq!(group_mask.as_ref(),Some(&mask));
        let RasterLayerNode::Pixel {mask:pixel_mask,..}=&children[0] else {panic!("pixel missing")};
        assert_eq!(pixel_mask.as_ref(),Some(&mask));
        retirement::retire_raster_snapshot(candidate);retirement::retire_raster_snapshot(base);
    }
}

/// 🖼️ Play-grid boot regression (ticket 26/09/19/SEMIO-TECH-PLAY-GRID-WITH-EVERY-APP, pane measured
/// blank on :6033 2026-09-21): the interactive document lane applies `add-layer-asset` through this
/// candidate authority, and the composite surface reads its pixels back out of the asset pool
/// through `semio_s_artifact_raster_raster_mutations::raster_asset`. The authority minted the handle from a RAW `(mime, data)` digest —
/// disagreeing with the canonical content-addressed id every other route mints — and inserted it
/// WITHOUT the decoded content, so the demo booted with `assetsJson == "{}"`; the snapshot clone
/// every subsequent mutation runs then rebuilt each handle field by field and dropped whatever
/// materialization was left.
#[test]
fn retained_asset_apply_and_snapshot_clone_keep_the_composite_pixels() {
    let asset = semio_s_artifact_raster_raster_io::semio_image_snapshot_from_raster_asset(&semio_s_artifact_raster_raster_examples::art_raster_demo::emblem_image_asset()).expect("fixture image decodes");
    let minted = semio_s_artifact_raster_raster_model::mint_raster_image_child("semio-emblem", &asset);
    let base = empty_raster_document();
    let layer_id = semio_s_artifact_raster_raster_model::layer_node_id(&base.layers[0]).to_string();
    let add = RasterMutation::AddLayerAsset(add_layer_asset::mutation::AddLayerAsset { asset_id: "semio-emblem".into(), asset: raster_fixture_payload(asset) });
    let added = drive_raster_candidate(&base, &add, 880);
    assert_eq!(added.assets.get("semio-emblem").expect("the retained apply inserts the asset child").child_id, minted.child_id, "the retained apply mints this artifact's own canonical content-addressed child id");
    assert!(semio_s_artifact_raster_raster_io::raster_asset(&added.assets, "semio-emblem").is_some(), "the composite reads its pixels back out of the applied asset pool");

    let rename = RasterMutation::RenameLayer(rename_layer::mutation::RenameLayer { layer_id, new_name: "Backdrop".into() });
    let renamed = drive_raster_candidate(&added, &rename, 881);
    assert!(semio_s_artifact_raster_raster_io::raster_asset(&renamed.assets, "semio-emblem").is_some(), "every later mutation clones the snapshot and must carry its materialized assets across");
    retire_raster_value_cold(add).unwrap();
    retire_raster_value_cold(minted).unwrap();
    retirement::retire_raster_snapshot(renamed);
    retirement::retire_raster_snapshot(added);
    retirement::retire_raster_snapshot(base);
}

/// 🧾️ LAW: an `add-layer-asset` whose image is larger than one retirement grant applies AND retires.
/// The byte owner used to answer `Pending { 0, 0 }` for any buffer over the grant, so the store refused
/// every asset over 4 KiB up front (`raster-store.mutation-asset-capacity`) — the curated demo's real
/// 512×512 emblem (25 KiB) was refused on every `setActiveExample` in the live pane (ticket
/// 26/09/19/SEMIO-TECH-PLAY-GRID-WITH-EVERY-APP, :6033 2026-09-23). The owner now releases from the tail
/// within each grant, the same contract draw's owned strings follow.
#[test]
fn an_asset_over_one_retirement_grant_applies_and_its_operation_retires_within_every_grant() {
    let asset = semio_s_artifact_raster_raster_io::semio_image_snapshot_from_raster_asset(&semio_s_artifact_raster_raster_examples::art_raster_demo::emblem_image_asset()).expect("fixture image decodes");
    let bytes = asset.frames.iter().map(|frame| frame.rgba8.len()).sum::<usize>();
    assert!(bytes > store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES * 4, "the demo emblem is real media, several grants long: {bytes} B");
    let base = empty_raster_document();
    let add = RasterMutation::AddLayerAsset(add_layer_asset::mutation::AddLayerAsset { asset_id: "semio-emblem".into(), asset: raster_fixture_payload(asset) });
    let added = drive_raster_candidate(&base, &add, 882);
    assert!(semio_s_artifact_raster_raster_io::raster_asset(&added.assets, "semio-emblem").is_some(), "the applied pool resolves the emblem's pixels");
    retire_raster_value_cold(add);
    retirement::retire_raster_snapshot(added);
    retirement::retire_raster_snapshot(base);
}

#[test]
fn raster_empty_snapshot_retires_to_terminal_without_hidden_allocation() {
    let snapshot = RasterSnapshot { schema: String::new(), id: String::new(), title: None, canvas: Default::default(), guides: Vec::new(), layers: Vec::new(), assets: RasterOwnedMap::new() };
    retire_raster_value_cold(snapshot);
}

#[test]
fn raster_owned_map_cap_plus_one_returns_exact_owner_and_populated_pages_retire_explicitly() {
    let mut assets = RasterOwnedMap::new();
    for index in 0..semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY {
        assets
            .insert(
                format!("asset-{index:02}"),
                store::os_store::artifact_child::ArtifactChild::new(
                    format!("child-{index:02}"),
                    semio_framework_artifact_reference::ArtifactRef { artifact_id: format!("artifact-{index:02}"), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "image".into() } },
                ),
            )
            .expect("fixed Raster map admits its exact item capacity");
    }
    let rejected_key = String::from("asset-overflow");
    let rejected_child_id = String::from("child-overflow");
    let key_pointer = rejected_key.as_ptr();
    let child_pointer = rejected_child_id.as_ptr();
    let rejected = assets
        .insert(
            rejected_key,
            store::os_store::artifact_child::ArtifactChild::new(rejected_child_id, semio_framework_artifact_reference::ArtifactRef { artifact_id: "overflow".into(), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "image".into() } }),
        )
        .expect_err("fixed Raster map rejects capacity plus one");
    assert_eq!(rejected.key.as_ptr(), key_pointer);
    assert_eq!(rejected.value.child_id.as_ptr(), child_pointer);

    let (old_key_pointer, old_child_pointer) = {
        let (key, child) = assets.entry_at(0).expect("first admitted Raster map entry");
        (key.as_ptr(), child.child_id.as_ptr())
    };
    let mut replacement_key = String::with_capacity(64);
    replacement_key.push_str("asset-00");
    let replacement_key_pointer = replacement_key.as_ptr();
    let replacement_child_id = String::from("replacement-child");
    let replacement_child_pointer = replacement_child_id.as_ptr();
    let mut replaced = match assets
        .insert_pre_admitted(
            replacement_key,
            store::os_store::artifact_child::ArtifactChild::new(
                replacement_child_id,
                semio_framework_artifact_reference::ArtifactRef { artifact_id: "replacement-artifact".into(), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "image".into() } },
            ),
        )
        .expect("replacement preserves fixed capacity")
    {
        RasterOwnedMapInsert::Replaced(previous) => previous,
        RasterOwnedMapInsert::Inserted => panic!("replacement returns the exact displaced pair"),
    };
    let (previous_key, previous_child) = replaced.take();
    assert_eq!(previous_key.as_ptr(), old_key_pointer);
    assert_eq!(previous_child.child_id.as_ptr(), old_child_pointer);
    let (installed_key, installed_child) = assets.entry_at(0).expect("replacement remains in stable order");
    assert_eq!(installed_key.as_ptr(), replacement_key_pointer);
    assert_eq!(installed_child.child_id.as_ptr(), replacement_child_pointer);
    retire_raster_value_cold((previous_key, previous_child));

    let snapshot = RasterSnapshot { schema: String::new(), id: String::new(), title: None, canvas: Default::default(), guides: Vec::new(), layers: Vec::new(), assets };
    retire_raster_value_cold(snapshot);
}

#[test]
fn raster_populated_dsl_materialization_max_plus_one_nested_cancel_fault_panic_and_close_are_exact() {
    let mut params = RasterOwnedMap::new();
    let mut first_key_pointer = std::ptr::null();
    for index in 0..semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY {
        let key = format!("key-{index:02}");
        if index == 0 {
            first_key_pointer = key.as_ptr();
        }
        let value = semio_framework_value::DslValue::Object(vec![("nested".into(), semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::String(format!("value-{index}")), semio_framework_value::DslValue::Object(vec![("leaf".into(), semio_framework_value::DslValue::uint(index as u64))])]))]);
        params.insert(key, value).expect("maximum populated DSL map remains exactly page admitted");
    }
    assert_eq!(params.len(), semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY);
    assert_eq!(params.entry_at(0).expect("first exact map owner remains installed").0.as_ptr(), first_key_pointer);

    let plus_one_key = String::from("key-plus-one");
    let plus_one_key_pointer = plus_one_key.as_ptr();
    let plus_one_value = semio_framework_value::DslValue::String("plus-one-value".into());
    let rejected = params.insert(plus_one_key, plus_one_value).expect_err("capacity plus one returns both exact owners");
    assert_eq!(rejected.key.as_ptr(), plus_one_key_pointer);
    assert_eq!(rejected.reason, "raster-map.item-capacity");

    let output = semio_framework_dsl_record::DslField::to_value(&params);
    let semio_framework_dsl_record::FieldValue::Map(projected) = &output else { panic!("a populated Raster owned map projects as a map") };
    assert_eq!(projected.len(), semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY);
    assert_eq!(params.len(), semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY);
    assert_eq!(params.entry_at(0).expect("the projection keeps the first exact key/value/page owner installed").0.as_ptr(), first_key_pointer);
    retire_raster_value_cold((rejected.key, rejected.value));

    let mut parsed = <RasterOwnedMap<semio_framework_value::DslValue> as semio_framework_dsl_record::DslField>::from_value(&output).expect("a populated Raster owned map parses its own projection");
    assert_eq!(parsed.len(), semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY);
    parsed.retire();
    let layer = RasterLayerNode::Adjustment { id: "dsl-output".into(), name: "DSL Output".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), adjustment_kind: "nested".into(), params };
    let snapshot = RasterSnapshot { schema: String::new(), id: String::new(), title: None, canvas: Default::default(), guides: Vec::new(), layers: vec![layer], assets: RasterOwnedMap::new() };
    retire_raster_value_cold(snapshot);
}

#[test]
fn raster_populated_serde_output_max_plus_one_nested_cancel_fault_panic_and_close_are_exact() {
    let mut params = RasterOwnedMap::new();
    let mut first_key_pointer = std::ptr::null();
    for index in 0..semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY {
        let key = format!("serde-key-{index:02}");
        if index == 0 {
            first_key_pointer = key.as_ptr();
        }
        let value = semio_framework_value::DslValue::Object(vec![("nested".into(), semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::String(format!("serde-value-{index}")), semio_framework_value::DslValue::Object(vec![("leaf".into(), semio_framework_value::DslValue::uint(index as u64))])]))]);
        params.insert(key, value).expect("maximum populated serde map remains exactly page admitted");
    }
    assert_eq!(params.len(), semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY);
    assert_eq!(params.entry_at(0).expect("first serde owner remains installed").0.as_ptr(), first_key_pointer);

    let plus_one_key = String::from("serde-key-plus-one");
    let plus_one_key_pointer = plus_one_key.as_ptr();
    let rejected = params.insert(plus_one_key, semio_framework_value::DslValue::String("serde-plus-one-value".into())).expect_err("serde capacity plus one returns both exact owners");
    assert_eq!(rejected.key.as_ptr(), plus_one_key_pointer);
    assert_eq!(rejected.reason, "raster-map.item-capacity");
    retire_raster_value_cold((rejected.key, rejected.value));

    let layer = RasterLayerNode::Adjustment { id: "serde-output".into(), name: "Serde Output".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), adjustment_kind: "nested".into(), params };
    let output = semio_framework_value::ToValue::to_value(&layer);
    let semio_framework_value::DslValue::Object(fields) = &output else { panic!("an adjustment layer projects as an object") };
    let projected = fields.iter().find(|(key, _)| key == "params").map(|(_, value)| value).expect("the projection carries the parameter map");
    let semio_framework_value::DslValue::Object(entries) = projected else { panic!("a populated parameter map projects as an object") };
    assert_eq!(entries.len(), semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY);
    let params = match &layer {
        RasterLayerNode::Adjustment { params, .. } => params,
        _ => unreachable!("serde fixture remains an adjustment"),
    };
    assert_eq!(params.len(), semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY);
    assert_eq!(params.entry_at(0).expect("the projection keeps the first exact owner installed").0.as_ptr(), first_key_pointer);

    let snapshot = RasterSnapshot { schema: String::new(), id: String::new(), title: None, canvas: Default::default(), guides: Vec::new(), layers: vec![layer], assets: RasterOwnedMap::new() };
    retire_raster_value_cold(snapshot);
}

#[test]
fn raster_populated_snapshot_output_max_plus_one_nested_cancel_fault_panic_and_close_are_exact() {
    let mut deepest = semio_framework_value::DslValue::String("deep-output-owner".into());
    for _ in 1..RASTER_MAXIMUM_NESTED_DEPTH {
        deepest = semio_framework_value::DslValue::Array(vec![deepest]);
    }
    let mut params = RasterOwnedMap::new();
    let mut first_param_pointer = std::ptr::null();
    for index in 0..semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY {
        let key = format!("output-param-{index:02}");
        if index == 0 {
            first_param_pointer = key.as_ptr();
        }
        let value = if index == 0 { std::mem::replace(&mut deepest, semio_framework_value::DslValue::Null) } else { semio_framework_value::DslValue::String(format!("output-value-{index}")) };
        params.insert(key, value).expect("maximum populated output parameter map remains exactly admitted");
    }
    let plus_one_param_key = String::from("output-param-plus-one");
    let plus_one_param_pointer = plus_one_param_key.as_ptr();
    let plus_one_param_value = String::from("rejected-output-value");
    let plus_one_param_value_pointer = plus_one_param_value.as_ptr();
    let rejected_param = params.insert(plus_one_param_key, semio_framework_value::DslValue::String(plus_one_param_value)).expect_err("output parameter capacity plus one returns both exact owners");
    assert_eq!(rejected_param.key.as_ptr(), plus_one_param_pointer);
    let rejected_param_value = match &rejected_param.value {
        semio_framework_value::DslValue::String(value) => value,
        _ => unreachable!("rejected output parameter remains the exact string variant"),
    };
    assert_eq!(rejected_param_value.as_ptr(), plus_one_param_value_pointer, "rejected output parameter returns the exact value allocation");
    assert_eq!(rejected_param.reason, "raster-map.item-capacity");
    retire_raster_value_cold((rejected_param.key, rejected_param.value));

    let mut assets = RasterOwnedMap::new();
    let mut first_asset_pointer = std::ptr::null();
    for index in 0..semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY {
        let key = format!("output-asset-{index:02}");
        if index == 0 {
            first_asset_pointer = key.as_ptr();
        }
        assets
            .insert(
                key,
                store::os_store::artifact_child::ArtifactChild::new(
                    format!("output-child-{index:02}"),
                    semio_framework_artifact_reference::ArtifactRef { artifact_id: format!("output-artifact-{index:02}"), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "image".into() } },
                ),
            )
            .expect("maximum populated output asset map remains exactly admitted");
    }
    let plus_one_asset_key = String::from("output-asset-plus-one");
    let plus_one_asset_pointer = plus_one_asset_key.as_ptr();
    let plus_one_asset_child = store::os_store::artifact_child::ArtifactChild::new(
        "output-child-plus-one".into(),
        semio_framework_artifact_reference::ArtifactRef { artifact_id: "output-artifact-plus-one".into(), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "image".into() } },
    );
    let plus_one_asset_child_pointer = plus_one_asset_child.child_id.as_ptr();
    let rejected_asset = assets.insert(plus_one_asset_key, plus_one_asset_child).expect_err("output asset capacity plus one returns both exact owners");
    assert_eq!(rejected_asset.key.as_ptr(), plus_one_asset_pointer);
    assert_eq!(rejected_asset.value.child_id.as_ptr(), plus_one_asset_child_pointer, "rejected output asset returns the exact child allocation");
    assert_eq!(rejected_asset.reason, "raster-map.item-capacity");
    retire_raster_value_cold((rejected_asset.key, rejected_asset.value));

    let layer = RasterLayerNode::Adjustment { id: "retained-output".into(), name: "Retained Output".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), adjustment_kind: "deep".into(), params };
    let snapshot = RasterSnapshot { schema: String::new(), id: String::new(), title: None, canvas: Default::default(), guides: Vec::new(), layers: vec![layer], assets };
    let packed = <RasterSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&snapshot);
    let decoded = <RasterSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&packed).expect("a populated Raster snapshot packs and decodes whole");
    assert_eq!(decoded.assets.len(), snapshot.assets.len(), "the whole-document pack carries every asset handle");
    assert_eq!(decoded.layers.len(), snapshot.layers.len(), "the whole-document pack carries every layer");
    retirement::retire_raster_snapshot(decoded);
    let params = match &snapshot.layers[0] {
        RasterLayerNode::Adjustment { params, .. } => params,
        _ => unreachable!("output fixture remains an adjustment"),
    };
    assert_eq!(params.entry_at(0).expect("fault and panic retain the first parameter owner").0.as_ptr(), first_param_pointer);
    assert_eq!(snapshot.assets.entry_at(0).expect("all mounted exporters retain the first asset owner").0.as_ptr(), first_asset_pointer);

    retire_raster_value_cold(snapshot);
}

#[test]
fn raster_maximum_combined_layer_and_value_depth_retires_to_terminal() {
    let mut value = semio_framework_value::DslValue::String("terminal".into());
    for _ in 1..32 {
        value = semio_framework_value::DslValue::Array(vec![value]);
    }
    let mut params = RasterOwnedMap::new();
    params.insert("deep".into(), value).expect("one fixed parameter page");
    let mut layer = RasterLayerNode::Adjustment { id: "adjustment".into(), name: "Adjustment".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), adjustment_kind: "levels".into(), params };
    for index in 1..32 {
        layer = RasterLayerNode::Group { id: format!("group-{index}"), name: "Group".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, children: vec![layer], style: None };
    }
    retire_raster_value_cold(RasterSnapshot { schema: String::new(), id: String::new(), title: None, canvas: Default::default(), guides: Vec::new(), layers: vec![layer], assets: RasterOwnedMap::new() });
}

#[test]
fn raster_nested_snapshot_and_child_handles_retire_one_owner_per_grant() {
    let mut params = RasterOwnedMap::new();
    params.insert("nested".repeat(16), semio_framework_value::DslValue::Object(vec![("array".repeat(16), semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::String("payload".repeat(64)), semio_framework_value::DslValue::String("tail".into())]))])).expect("bounded fixture operation succeeds");
    let adjustment = RasterLayerNode::Adjustment { id: "adjustment".into(), name: "Adjustment".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), adjustment_kind: "levels".into(), params };
    let mut snapshot = empty_raster_document();
    snapshot.title = Some("Nested raster".into());
    snapshot.layers.push(RasterLayerNode::Group { id: "group".into(), name: "Group".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, children: vec![adjustment], style: None });
    snapshot
        .assets
        .insert(
            "asset".into(),
            store::os_store::artifact_child::ArtifactChild::new("child".into(), semio_framework_artifact_reference::ArtifactRef { artifact_id: "artifact".into(), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "image".into() } }),
        )
        .expect("bounded fixture operation succeeds");
    retire_raster_value_cold(snapshot);
}

#[test]
fn raster_owner_caps_and_all_mutation_variants_retire_one_owner_per_grant() {
    use protocol::OpText;
    use semio_s_artifact_raster_raster_model::RasterSelectionSpan;
    use semio_s_artifact_raster_raster_mutations::text::RasterMutationDsl;

    let selection = |coverage| {
        let spans = vec![RasterSelectionSpan { start: 0, length: 2, coverage }];
        let wire = RasterMutationDsl::ApplyFilter {
            layer_id: "pixel".into(),
            filter: "brightness".into(),
            params: semio_s_artifact_raster_raster_mutations_pixels::apply_filter::amount_params(0.0),
            selection: Some(spans),
        };
        let RasterMutation::ApplyFilter(operation) = RasterMutation::parse_op(&wire.print_op()).expect("receive authored coverage") else {
            panic!("expected the authored selection-bearing operation");
        };
        operation.selection.expect("the Raster wire carries its packed selection")
    };
    let pixel =
        || Box::new(RasterLayerNode::Pixel { id: "pixel".into(), name: "Pixel".into(), visible: true, locked: false, clipping: false, alpha_locked: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, width: Some(1), height: Some(1), image_key: None, content: None, style: None });
    let mutations = vec![
        RasterMutation::CreateLayer(create_layer::mutation::CreateLayer { parent_id: Some("root".into()), index: 0, layer: pixel() }),
        RasterMutation::DeleteLayer(delete_layer::mutation::DeleteLayer { layer_id: "pixel".into() }),
        RasterMutation::ReorderLayers(reorder_layers::mutation::ReorderLayers { layer_id: "pixel".into(), parent_id: Some("root".into()), index: 1 }),
        RasterMutation::RenameLayer(rename_layer::mutation::RenameLayer { layer_id: "pixel".into(), new_name: "Renamed".into() }),
        RasterMutation::ChangeLayerLocked(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_locked::ChangeLayerLocked {layer_id:"pixel".into(),expected:false,locked:true}),
        RasterMutation::ChangeLayerVisible(change_layer_visible::mutation::ChangeLayerVisible { layer_id: "pixel".into(), new_visible: false }),
        RasterMutation::ChangeLayerOpacity(change_layer_opacity::mutation::ChangeLayerOpacity { layer_id: "pixel".into(), new_opacity: 0.5 }),
        RasterMutation::ChangeLayerBlendMode(change_layer_blend_mode::mutation::ChangeLayerBlendMode { layer_id: "pixel".into(), new_blend_mode: "multiply".parse().unwrap() }),
        RasterMutation::MoveLayer(move_layer::mutation::MoveLayer { layer_id: "pixel".into(), new_x: 1.0, new_y: 2.0 }),
        RasterMutation::ResizeLayer(resize_layer::mutation::ResizeLayer { layer_id: "pixel".into(), new_width: 2, new_height: 3 }),
        RasterMutation::ChangeLayerAdjustmentKind(change_layer_adjustment_kind::mutation::ChangeLayerAdjustmentKind { layer_id: "pixel".into(), new_adjustment_kind: "levels".into(), params: None }),
        RasterMutation::AddLayerAsset(add_layer_asset::mutation::AddLayerAsset { asset_id: "asset".into(), asset: raster_fixture_payload(semio_s_artifact_raster_raster_model::semio_image_from_rgba8(1,1,vec![1,2,3,255])) }),
        RasterMutation::RemoveLayerAsset(remove_layer_asset::mutation::RemoveLayerAsset { asset_id: "asset".into() }),
        RasterMutation::ChangeLayerPixels(semio_s_artifact_raster_raster_mutations_pixels::change_layer_pixels::ChangeLayerPixels { layer_id: "pixel".into(), expected_image_key: Some("previous".into()), content: semio_s_artifact_raster_raster_model::RasterPixelContent { image_key: Some("next".into()), width: None, height: None }, transform: None }),
        RasterMutation::ChangeLayerMask(semio_s_artifact_raster_raster_mutations_pixels::change_layer_mask::ChangeLayerMask {
            layer_id: "pixel".into(),
            expected: Some(semio_s_artifact_raster_raster_model::RasterLayerMask { enabled: true, linked: true, invert: false, width: None, height: None, image_key: Some("previous".into()), transform: RasterTransform::default() }),
            mask: Some(semio_s_artifact_raster_raster_model::RasterLayerMask { enabled: true, linked: false, invert: true, width: Some(2), height: Some(3), image_key: Some("next".into()), transform: RasterTransform::default() }),
        }),
        RasterMutation::ChangeLayerAdjustmentParameter(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_adjustment_parameter::ChangeLayerAdjustmentParameter {layer_id:"tone".into(),parameter:"brightness".into(),expected:None,value:Some(semio_s_artifact_raster_raster_model::RasterAdjustmentValue::decimal(0.25))}),
        RasterMutation::ChangeLayerTransform(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_transform::ChangeLayerTransform {layer_id:"pixel".into(),expected:RasterTransform::default(),transform:RasterTransform {x:2.0,y:3.0,..Default::default()}}),
        RasterMutation::PaintStroke(semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::PaintStroke {
            layer_id: "pixel".into(),
            target: "mask".into(),
            tool: "eraser".into(),
            brush: semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::RasterBrush { pressure_size: false, pressure_opacity: false, size: 3.0, hardness: 0.5, opacity: 0.75, color: vec![0.2, 0.2, 0.2, 1.0] },
            points: vec![semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::RasterStrokePoint { pressure: 255, x: 0.5, y: 0.5 }, semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::RasterStrokePoint { pressure: 255, x: 1.5, y: 2.5 }],
            selection: Some(selection(255)),
            split: None,
        }),
        RasterMutation::FillRegion(semio_s_artifact_raster_raster_mutations_pixels::fill_region::FillRegion {
            layer_id: "pixel".into(),
            target: "mask".into(),
            seed: semio_s_artifact_raster_raster_mutations_pixels::fill_region::RasterSeed { x: 1, y: 2 },
            tolerance: 32,
            color: vec![0.2, 0.2, 0.2, 1.0],
            selection: Some(selection(255)),
        }),
        RasterMutation::ApplyFilter(semio_s_artifact_raster_raster_mutations_pixels::apply_filter::ApplyFilter {
            layer_id: "pixel".into(),
            filter: "brightness".into(),
            params: semio_s_artifact_raster_raster_mutations_pixels::apply_filter::amount_params(-0.25),
            selection: Some(selection(128)),
        }),
        semio_s_artifact_raster_raster_mutations_pixels::transform_image::crop_image("pixel", 1, 2, 3, 4),
        semio_s_artifact_raster_raster_mutations_pixels::fill_selection::fill_selection("pixel", "mask", [0.5, 0.5, 0.5, 1.0]),
        semio_s_artifact_raster_raster_mutations_pixels::gradient_fill::gradient_fill("pixel", "pixels", semio_s_artifact_raster_raster_mutations_pixels::gradient_fill::RasterGradient {
            shape: "linear".into(),
            start: [0, 0],
            end: [4, 0],
            stops: vec![
                semio_s_artifact_raster_raster_mutations_pixels::gradient_fill::RasterGradientStop { at: 0, color: vec![0, 0, 0, 255] },
                semio_s_artifact_raster_raster_mutations_pixels::gradient_fill::RasterGradientStop { at: 65536, color: vec![255, 255, 255, 255] },
            ],
            dither: false,
            opacity: 255,
        }),
        RasterMutation::RetouchStroke(semio_s_artifact_raster_raster_mutations_pixels::retouch_stroke::RetouchStroke {
            layer_id: "pixel".into(),
            retouch: semio_s_artifact_raster_raster_mutations_pixels::retouch_stroke::RasterRetouch { kind: "clone".into(), offset: [2, -3], range: "all".into() },
            stroke: semio_s_artifact_raster_raster_mutations_pixels::retouch_stroke::RasterRetouchPath { points: vec![[8, 8], [40, 8]], size: 64, hardness: 255, strength: 128 },
            selection: Some(selection(255)),
        }),
        RasterMutation::WritePixelRegion(semio_s_artifact_raster_raster_mutations_pixels::write_pixel_region::WritePixelRegion {
            layer_id: "pixel".into(),
            target: "pixels".into(),
            x: 0,
            y: 0,
            width: 1,
            height: 1,
            samples: vec![1, 2, 3, 255],
            runs: Vec::new(),
        }),        RasterMutation::UngroupLayer(semio_s_artifact_raster_raster_mutations_layers::ungroup_layer::UngroupLayer { layer_id: "root".into() }),
        RasterMutation::ChangeCanvas(semio_s_artifact_raster_raster_mutations_layer_props::change_canvas::ChangeCanvas { expected: semio_s_artifact_raster_raster_model::RasterCanvas::centered(1, 1), canvas: semio_s_artifact_raster_raster_model::RasterCanvas::centered(2, 3) }),
        RasterMutation::ChangeGuides(semio_s_artifact_raster_raster_mutations_layer_props::change_guides::ChangeGuides { expected: Vec::new(), guides: vec![semio_s_artifact_raster_raster_model::RasterGuide { axis: Default::default(), position: 1.0 }] }),
        RasterMutation::ChangeLayerClipping(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_clipping::ChangeLayerClipping { layer_id: "pixel".into(), clipping: true }),
        RasterMutation::ChangeLayerContent(semio_s_artifact_raster_raster_mutations_pixels::change_layer_content::ChangeLayerContent {
            layer_id: "pixel".into(),
            expected_image_key: Some("previous".into()),
            content: None,
            pixels: semio_s_artifact_raster_raster_model::RasterPixelContent { image_key: Some("next".into()), width: Some(1), height: Some(1) },
            transform: None,
        }),
        RasterMutation::ChangeLayerAlphaLocked(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_alpha_locked::ChangeLayerAlphaLocked { layer_id: "pixel".into(), alpha_locked: true }),
        RasterMutation::EraseSimilar(semio_s_artifact_raster_raster_mutations_pixels::erase_similar::EraseSimilar { layer_id: "pixel".into(), target: "pixels".into(), seed: semio_s_artifact_raster_raster_mutations_pixels::fill_region::RasterSeed { x: 0, y: 0 }, tolerance: 32, contiguous: true, selection: None }),
        RasterMutation::ChangeLayerStyle(semio_s_artifact_raster_raster_mutations_pixels::change_layer_style::ChangeLayerStyle { layer_id: "pixel".into(), style: Some(semio_s_artifact_raster_raster_model::LayerStyle { drop_shadow: Some(Default::default()), ..Default::default() }) }),
    ];
    assert_eq!(mutations.len(), <RasterMutation as protocol::SemanticMutation<RasterSnapshot>>::kinds().len());
    for mutation in mutations {
        retire_raster_value_cold(mutation).expect("each original mutation owner retires");
    }
}

#[test]
fn raster_envelope_caps_and_plus_one_page_return_the_exact_fixed_owner() {
    assert_eq!(store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES, 4_096);
    assert_eq!(store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_MAXIMUM_PAGES, 64);
    assert_eq!(store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES, 262_144);
    let mut exact = [0; store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES];
    exact[0] = 0x52;
    exact[store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES - 1] = 0x7f;
    let rejected = store::os_store::owned_schema_decode::ArtifactEnvelopeDecodePage::try_from_array(exact, store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES + 1).expect_err("page cap plus one returns the exact caller owner");
    assert_eq!(rejected[0], 0x52);
    assert_eq!(rejected[store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES - 1], 0x7f);
}

//#region 🔖️CommandEnvelopeTests
/// 🎫️ CW7 command-envelope law (`POLICY_COMMAND_ENVELOPE_COMPLETENESS_ALLOWLIST`): proves
/// `RasterMutation`'s `Edit` round-trips through `protocol::MutationEnvelope`s beside this file's
/// existing pack round-trip law (same pattern as `mathematical_protocol`'s own
/// `command_envelope_round_trip_holds_for_an_applied_operation`).
#[semio_framework_async_macros::async_test]
async fn command_envelope_round_trip_holds_for_an_applied_operation() {
    use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
    use protocol::{ArtifactId, Edit, SchemaId};

    let envelope = store::os_store::document_materialize::create_document_envelope::<RasterSnapshot, RasterMutation>(RASTER_DOCUMENT_SCHEMA, "command-envelope-demo", empty_raster_document(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut store = store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("valid artifact store fixture");
    store.install_document_store_owners_exact(raster_document_store_owners().expect("the Raster owner catalog funds")).map_err(|(error, _)| error).expect("the Raster owner catalog installs on a fresh store");
    store
        .dispatch(store::os_store::store_schema::ArtifactCommand::Apply {
            mutations: vec![RasterMutation::CreateLayer(create_layer::mutation::CreateLayer {
                parent_id: None,
                index: 0,
                layer: Box::new(RasterLayerNode::Pixel {
                    id: "command-envelope-pixel".into(),
                    name: "Command Envelope Pixel".into(),
                    visible: true, locked: false, clipping: false, alpha_locked: false,
                    opacity: 1.0,
                    blend_mode: Default::default(),
                    transform: RasterTransform::default(),
                    mask: None,
                    width: Some(32),
                    height: Some(32),
                    image_key: None,
                    content: None,
                    style: None,
                }),
            })],
            transaction: None,
        }, &mut semio_plugin::artifact_app_laws::fixture_identity())
        .await
        .expect("apply");
    let edit: &Edit<RasterMutation> = store.envelope().vcs.edits.last().expect("dispatch must have recorded an edit");
    semio_os_store_test_support::assert_command_envelope_round_trip::<RasterSnapshot, RasterMutation>(edit, &ArtifactId(store.envelope().id.clone()), &SchemaId(store.envelope().schema.clone())).await;
    semio_os_store_test_support::close_plain_test_store(&mut store);
}
//#endregion 🔖️CommandEnvelopeTests

#[test]
fn retained_mask_mutations_match_cold_apply_and_undo() {
    use protocol::{ColdMutation, Mutation};
    let fixture: serde_json::Value = serde_json::from_str(runtime_fixture_text("../../../../../🧬️schema/🧬️mutations/🎭️change-layer-mask/🧪️tests/🔣️.json")).unwrap();
    for (index, case) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let mut source = fixture["before"].clone();
        let resolve = |key: &serde_json::Value| key.as_str().map(|key| fixture[key].clone()).unwrap_or(serde_json::Value::Null);
        source["layers"][0]["mask"] = resolve(&case["before"]);
        let base: RasterSnapshot = semio_framework_pack_json::from_json_str(&source.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let operation: RasterMutation = semio_framework_pack_json::from_json_str(&serde_json::json!({"mutation":"changeLayerMask","layerId":"paint","expected":resolve(&case["before"]),"mask":resolve(&case["after"])}).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let inverse = operation.inverse(&base).expect("valid retained mutation inverse fixture").remove(0);
        let (diff, _) = operation.diff(&base).into_parts();
        let cold = protocol::apply_diff_cold(&diff, &base).unwrap();
        let candidate = drive_raster_candidate(&base, &operation, 930 + index as u64);
        assert_eq!(candidate, cold);
        let restored = drive_raster_candidate(&candidate, &inverse, 940 + index as u64);
        assert_eq!(restored, base);
        protocol::MutationDiff::retire_cold(diff);
        for document in [base, cold, candidate, restored] { retirement::retire_raster_snapshot(document); }
        protocol::Mutation::retire_cold(operation);
        protocol::Mutation::retire_cold(inverse);
    }
}

#[test]
fn retained_adjustment_parameters_match_cold_apply_and_undo() {
    use protocol::{ColdMutation, Mutation};
    let fixture:serde_json::Value=serde_json::from_str(runtime_fixture_text("../../../../../🧬️schema/🧬️mutations/🎛️change-layer-adjustment-parameter/🧪️tests/🔣️.json")).unwrap();
    for (index,row) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let parameter=row["parameter"].as_str().unwrap();
        let mut source=serde_json::json!({"schema":"raster.document","id":"retained-tone","canvas":{"x":-256.0,"y":-256.0,"width":512,"height":512},"layers":[{"kind":"adjustment","id":"tone","name":"Tone","adjustmentKind":"brightnessContrast","params":{"metadata":"preserve"}}]});
        if !row["before"].is_null() {source["layers"][0]["params"][parameter]=row["before"].clone();}
        let before:RasterSnapshot=semio_framework_pack_json::from_json_str(&source.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let operation:RasterMutation=semio_framework_pack_json::from_json_str(&serde_json::json!({"mutation":"changeLayerAdjustmentParameter","layerId":"tone","parameter":parameter,"expected":row["before"],"value":row["after"]}).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let inverse=operation.inverse(&before).expect("valid retained mutation inverse fixture").remove(0);let (diff,_)=operation.diff(&before).into_parts();let cold=protocol::apply_diff_cold(&diff, &before).unwrap();
        let candidate=drive_raster_candidate(&before,&operation,960+index as u64);assert_eq!(candidate,cold);
        let restored=drive_raster_candidate(&candidate,&inverse,970+index as u64);assert_eq!(restored,before);
        protocol::MutationDiff::retire_cold(diff);for document in [before,cold,candidate,restored] {retirement::retire_raster_snapshot(document);}
        operation.retire_cold();inverse.retire_cold();
    }
}

#[test]
fn retained_adjustment_kind_changes_match_cold_apply_and_undo() {
    use protocol::{ColdMutation, Mutation};
    for (index,kind) in semio_s_artifact_raster_raster_model::RASTER_ADJUSTMENT_KINDS.iter().enumerate() {
        let source=serde_json::json!({"schema":"raster.document","id":"retained-kind","canvas":{"x":-256.0,"y":-256.0,"width":512,"height":512},"layers":[{"kind":"adjustment","id":"tone","name":"Tone","adjustmentKind":"brightnessContrast","params":{"brightness":0.25,"metadata":"preserve"}}]});
        let before:RasterSnapshot=semio_framework_pack_json::from_json_str(&source.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        if *kind=="brightnessContrast" {retirement::retire_raster_snapshot(before);continue;}
        let operation:RasterMutation=semio_framework_pack_json::from_json_str(&serde_json::json!({"mutation":"changeLayerAdjustmentKind","layerId":"tone","newAdjustmentKind":kind}).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let inverse=operation.inverse(&before).expect("valid retained mutation inverse fixture").remove(0);let (diff,_)=operation.diff(&before).into_parts();let cold=protocol::apply_diff_cold(&diff, &before).unwrap();
        let candidate=drive_raster_candidate(&before,&operation,990+index as u64);assert_eq!(candidate,cold);
        let restored=drive_raster_candidate(&candidate,&inverse,1000+index as u64);assert_eq!(restored,before);
        protocol::MutationDiff::retire_cold(diff);for document in [before,cold,candidate,restored] {retirement::retire_raster_snapshot(document);}
        operation.retire_cold();inverse.retire_cold();
    }
}

#[test]
fn retained_asset_insertion_at_full_capacity_refuses_without_changing_source() {
    let mut base=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
    let asset=semio_s_artifact_raster_raster_model::RasterImageAsset {mime:"image/png".into(),data:semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage {width:1,height:1,pixels:vec![1,2,3,255]}).unwrap()};
    for index in 0..semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY {let key=format!("capacity-{index}");base.assets.insert(key.clone(),semio_s_artifact_raster_raster_io::mint_raster_asset_child(&key,&asset)).unwrap();}
    let before=base.clone();
    let operation=RasterMutation::AddLayerAsset(add_layer_asset::AddLayerAsset {asset_id:"overflow".into(),asset:raster_fixture_payload(semio_s_artifact_raster_raster_io::semio_image_snapshot_from_raster_asset(&asset).unwrap())});
    let mut apply=RasterOneItemApply::new();
    let mut refusal=None;
    for _ in 0..200_000 {
        match with_raster_effect(raster_test_wallet(), |effect| apply.advance(&base, &operation, semio_framework_job::OperationId(980), semio_framework_job::Generation(1), effect)) {
            Err(error)=>{refusal=Some(error.into_message());break;},
            Ok((Some(_),_))=>panic!("capacity overflow published"),
            Ok((None,_))=>{}
        }
    }
    assert!(refusal.is_some_and(|message|message.contains("raster-map.item-capacity")));
    assert_eq!(base,before);
    let wallet=raster_test_wallet();
    for _ in 0..200_000 {
        if apply.terminal_is_empty(){break;}
        let demand=apply.close_demands(store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES).unwrap();
        let grant=semio_framework_value::retained_clone::RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:wallet.maximum_copy_bytes.max(demand.copy_bytes),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth.max(1)};
        with_raster_effect(grant, |effect| apply.close_step(effect)).result.unwrap();
    }
    assert!(apply.terminal_is_empty());
    drop(apply);
    protocol::Mutation::retire_cold(operation);
    retirement::retire_raster_snapshot(base);
    retirement::retire_raster_snapshot(before);
}

#[test]
fn retained_layer_clone_preserves_protection_during_history_replay() {
    let fixture:serde_json::Value=serde_json::from_str(runtime_fixture_text("../../../../../../../../../../../../../../🧰️framework/🔨️modules/🗺️surface/🎨️paint/🧪️tests/🧫️fixtures/🔒️protection/🔣️.json")).unwrap();
    let mut base=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();base.layers=semio_framework_pack_json::from_json_str(&fixture["layers"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let operation=RasterMutation::RenameLayer(rename_layer::RenameLayer {layer_id:"locked-pixel".into(),new_name:"Accepted history".into()});
    let candidate=drive_raster_candidate(&base,&operation,981);
    for row in fixture["cases"].as_array().unwrap() {let id=row["id"].as_str().unwrap();assert_eq!(semio_s_artifact_raster_raster_model::layer_protection(&candidate.layers,id),semio_s_artifact_raster_raster_model::layer_protection(&base.layers,id));}
    let operation=RasterMutation::RenameLayer(rename_layer::RenameLayer {layer_id:"locked-pixel".into(),new_name:"locked-pixel".into()});
    let restored=drive_raster_candidate(&candidate,&operation,982);assert_eq!(restored,base);
    retirement::retire_raster_snapshot(restored);retirement::retire_raster_snapshot(candidate);retirement::retire_raster_snapshot(base);
}

#[semio_framework_async_macros::async_test]
async fn raster_close_diagnosis_direct_store_add_layer_releases_all_owners() {
    let document=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
    let envelope=store::os_store::document_materialize::create_document_envelope::<RasterSnapshot,RasterMutation>(RASTER_DOCUMENT_SCHEMA,"close-owner-law",document,None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut document=store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope,protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap();
    document.install_document_store_owners_exact(raster_document_store_owners().expect("the Raster owner catalog funds")).map_err(|(error, _)| error).expect("the Raster owner catalog installs on a fresh store");
    document.dispatch(store::os_store::store_schema::ArtifactCommand::Apply{mutations:vec![RasterMutation::CreateLayer(create_layer::mutation::CreateLayer{parent_id:None,index:0,layer:Box::new(semio_s_artifact_raster_raster_model::create_pixel_layer("Close",512,512))})],transaction:None}, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.unwrap();
    semio_os_store_test_support::close_plain_test_store(&mut document);
    assert!(document.close_owned_store_terminal_is_empty(),"direct store AddLayer closure must release all owners");
}

fn runtime_fixture_text(relative: &str) -> &'static str {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    Box::leak(std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("fixture {}: {error}", path.display())).into_boxed_str())
}

#[test]
fn original_binary_replays_image_selection_and_pixel_samples() {
    use semio_os_kernel::{original_receiving::{ReceivingStock,receive_to_completion},OpBinary,OpText};
    use semio_s_artifact_raster_raster_mutations::text::{RasterMutationDsl,raster_mutation_to_dsl};
    use semio_s_artifact_raster_raster_model::{RasterSelectionSpan,SemioColorspace,SemioImageFrame,SemioImageMetadataEntry};

    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../receiving.json")).unwrap();
    let stock=ReceivingStock {
        stock:semio_framework_value::RetainedCloneGrant {
            maximum_items:1<<20,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,
            maximum_release_bytes:1<<30,maximum_depth:128,
        },
        quantum:raster_test_wallet(),fuel:1<<22,
    };
    let receive=|wire:&RasterMutationDsl,tag:u64| {
        let encoded=wire.encode_op().expect("authored Raster binary");
        assert_eq!(&encoded[..2],&[fixture["format"].as_u64().unwrap() as u8,tag as u8]);
        let mut source=vec![0xa6,0x11,0x3c];
        source.extend_from_slice(&encoded);
        let end=source.len();
        source.extend_from_slice(&[0xff,0x00]);
        receive_to_completion::<RasterMutation>(&source,(3,end),stock)
            .unwrap_or_else(|error|panic!("original Raster receiving for wire tag {tag}: {}",error.message()))
    };

    let adjustment=&fixture["adjustment"];
    let mut params=RasterOwnedMap::new();
    let id=adjustment["id"].as_str().unwrap();
    let tone=adjustment["tone"].as_str().unwrap();
    let value=adjustment["value"].as_f64().unwrap();
    params.insert(tone.into(),semio_framework_value::DslValue::float(value)).expect("fixture tone parameter");
    let original=RasterMutationDsl::CreateLayer {
        parent_id:None,index:0,layer:Box::new(RasterLayerNode::Adjustment {
            id:id.into(),name:"Tone".into(),visible:true,locked:false,clipping:false,opacity:1.0,blend_mode:Default::default(),
            transform:RasterTransform::default(),adjustment_kind:"brightnessContrast".into(),params,
        }),
    };
    let received=receive(&original,adjustment["tag"].as_u64().unwrap());
    let RasterMutation::CreateLayer(create)=&received else {panic!("expected Raster adjustment layer");};
    let RasterLayerNode::Adjustment {params,..}=&*create.layer else {panic!("expected Raster tone map");};
    assert_eq!(params.get(tone),Some(&semio_framework_value::DslValue::float(value)));
    assert_eq!(received.encode_op().unwrap(),original.encode_op().unwrap());
    retire_raster_value_cold(received).expect("retire received Raster adjustment");
    retire_raster_value_cold(original).expect("retire authored Raster adjustment");

    let asset=&fixture["asset"];
    let mut image=semio_s_artifact_raster_raster_model::semio_image_from_rgba8(
        asset["width"].as_u64().unwrap() as u32,asset["height"].as_u64().unwrap() as u32,vec![],
    );
    image.colorspace=SemioColorspace::GrayscaleAlpha;
    image.bit_depth=asset["depth"].as_u64().unwrap() as u8;
    image.frames=asset["frameDelays"].as_array().unwrap().iter().zip(asset["frames"].as_array().unwrap()).map(|(delay,rgba)|{
        SemioImageFrame {delay_ms:delay.as_u64().unwrap() as u32,rgba8:serde_json::from_value(rgba.clone()).unwrap()}
    }).collect();
    image.icc=Some(semio_framework_io_base64::base64_standard_decode(asset["icc"].as_str().unwrap()).unwrap());
    image.metadata=asset["metadata"].as_object().unwrap().iter().map(|(key,value)|{
        SemioImageMetadataEntry {key:key.clone(),value:value.as_str().unwrap().into()}
    }).collect();
    let expected=RasterMutation::AddLayerAsset(add_layer_asset::AddLayerAsset {
        asset_id:asset["id"].as_str().unwrap().into(),asset:raster_fixture_payload(image),
    });
    let original=raster_mutation_to_dsl(&expected);
    let text=original.print_op();
    for octets in asset["frameBase64"].as_array().unwrap().iter().chain(std::iter::once(&asset["iccBase64"])) {
        assert!(text.contains(&format!("\"{}\"",octets.as_str().unwrap())));
    }
    let received=receive(&original,asset["tag"].as_u64().unwrap());
    assert_eq!(received,expected);
    assert_eq!(received.encode_op().unwrap(),original.encode_op().unwrap());
    retire_raster_value_cold(received).expect("retire received Raster mutation");
    retire_raster_value_cold(original).expect("retire authored Raster mutation");
    retire_raster_value_cold(expected).expect("retire expected Raster mutation");

    let paged=&fixture["pagedFrame"];
    let width=paged["width"].as_u64().unwrap() as u32;
    let height=paged["height"].as_u64().unwrap() as u32;
    let multiplier=paged["multiplier"].as_u64().unwrap() as usize;
    let offset=paged["offset"].as_u64().unwrap() as usize;
    let pixels=(0..width as usize*height as usize*4).map(|index|(index*multiplier+offset) as u8).collect::<Vec<_>>();
    let byte_length=paged["byteLength"].as_u64().unwrap() as usize;
    assert_eq!(pixels.len(),byte_length);
    let expected=RasterMutation::AddLayerAsset(add_layer_asset::AddLayerAsset {
        asset_id:"paged-fixture".into(),
        asset:raster_fixture_payload(semio_s_artifact_raster_raster_model::semio_image_from_rgba8(width,height,pixels)),
    });
    let original=raster_mutation_to_dsl(&expected);
    let encoded=original.encode_op().unwrap();
    assert!((byte_length..byte_length+256).contains(&encoded.len()),"asset frame octets must remain compact");
    let received=receive(&original,asset["tag"].as_u64().unwrap());
    assert_eq!(received,expected);
    assert_eq!(received.encode_op().unwrap(),encoded);
    for value in [received,expected] {retire_raster_value_cold(value).expect("retire paged Raster image");}
    retire_raster_value_cold(original).expect("retire authored paged Raster image");

    let selection=&fixture["selection"];
    let spans=selection["spans"].as_array().unwrap().iter().map(|row|RasterSelectionSpan {
        start:row["start"].as_u64().unwrap() as u32,length:row["length"].as_u64().unwrap() as u32,
        coverage:row["coverage"].as_u64().unwrap() as u32,
    }).collect::<Vec<_>>();
    let wire=RasterMutationDsl::FillSelection {
        layer_id:selection["id"].as_str().unwrap().into(),target:selection["target"].as_str().unwrap().into(),
        color:serde_json::from_value(selection["color"].clone()).unwrap(),
        selection:Some(spans.clone()),
    };
    let text=wire.print_op();
    let parsed=RasterMutationDsl::parse_op(&text).expect("selection span records round-trip in the text grammar");
    assert_eq!(parsed,wire);
    retire_raster_value_cold(parsed).expect("retire parsed Raster selection");
    let received=receive(&wire,selection["tag"].as_u64().unwrap());
    let RasterMutation::FillSelection(fill)=&received else {panic!("expected received Raster fill");};
    assert!(fill.selection.as_ref().unwrap().iter().eq(&spans));
    assert_eq!(received.encode_op().unwrap(),wire.encode_op().unwrap());
    retire_raster_value_cold((received,wire)).expect("retire received and authored Raster selection");

    let samples=&fixture["samples"];
    let bytes: Vec<u8> = serde_json::from_value(samples["bytes"].clone()).unwrap();
    let expected = RasterMutation::WritePixelRegion(semio_s_artifact_raster_raster_mutations_pixels::write_pixel_region::WritePixelRegion {
        layer_id: "painted-fixture".into(), target: "pixels".into(), x: 0, y: 0, width: 5, height: 1,
        samples: bytes.clone(), runs: Vec::new(),
    });
    let wire = raster_mutation_to_dsl(&expected);
    let text=wire.print_op();
    assert!(text.contains(&format!("\"{}\"",samples["base64"].as_str().unwrap())));
    let parsed=RasterMutationDsl::parse_op(&text).expect("pixel sample octets round-trip in the text grammar");
    assert_eq!(parsed,wire);
    retire_raster_value_cold(parsed).expect("retire parsed Raster samples");
    let received=receive(&wire,samples["tag"].as_u64().unwrap());
    let RasterMutation::WritePixelRegion(region)=&received else {panic!("expected received Raster samples");};
    assert_eq!(region.samples,bytes);
    assert_eq!(received.encode_op().unwrap(),wire.encode_op().unwrap());
    retire_raster_value_cold((received,wire,expected)).expect("retire received and authored Raster samples");
}

/// ⚖️ An added image loads through the cursor a plugin uses, quoted as the document load quotes it, in
/// turns that grow with 64 KiB pages and not with bytes, and arrives equal to the authored one.
#[test]
fn an_added_image_loads_in_page_runs_as_hydration_quotes_it() {
    use semio_os_kernel::{original_receiving::{ReceivingStock,receive_as_hydration},OpBinary};
    use semio_s_artifact_raster_raster_mutations::text::raster_mutation_to_dsl;

    let stock=ReceivingStock {
        stock:semio_framework_value::RetainedCloneGrant {maximum_items:1<<30,maximum_copy_bytes:1<<40,maximum_capacity_bytes:1<<40,maximum_release_bytes:1<<40,maximum_depth:128},
        quantum:semio_framework_value::RetainedCloneGrant {maximum_items:4096,maximum_copy_bytes:1<<18,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:128},
        fuel:1<<40,
    };
    for side in [128u32,1000,2048] {
        let pixels=(0..side as usize*side as usize*4).map(|index|(index*31+7) as u8).collect::<Vec<_>>();
        let pages=pixels.len().div_ceil(65_536);
        let expected=RasterMutation::AddLayerAsset(add_layer_asset::AddLayerAsset {
            asset_id:"load-law".into(),asset:raster_fixture_payload(semio_s_artifact_raster_raster_model::semio_image_from_rgba8(side,side,pixels)),
        });
        let original=raster_mutation_to_dsl(&expected);
        let source=original.encode_op().expect("authored Raster binary");
        let (received,turns)=receive_as_hydration::<RasterMutation>(&source,(0,source.len()),stock)
            .unwrap_or_else(|error|panic!("{side}x{side}: {}",error.message()));
        println!("LOAD {side}x{side} turns={turns} pages={pages}");
        assert!(turns<=2*pages+400,"{side}x{side} takes {turns} turns for {pages} pages");
        assert_eq!(received,expected);
        for value in [received,expected] {retire_raster_value_cold(value).expect("retire loaded Raster image");}
        retire_raster_value_cold(original).expect("retire authored Raster image");
    }
}
