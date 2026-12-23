//! 🧪️ One large Draw gesture drives the real persisted codec and the real precommit causal message writer.
//! Mount in `💾️store-preparation/🦀️.rs`: `#[cfg(test)] #[path="🧪️tests/🔬️large-content/🦀️.rs"] mod large_content_tests;`
//! and give its dev-dependencies `semio-framework-value = { workspace = true, features = ["testkit"] }`.
use protocol::OpBinary;
use semio_framework_value::{testing::fx, FromValue, RetainedCloneGrant, RetirementDemand};
use semio_s_artifact_draw_drawing_model::{create_drawing_shape_layer_rect, identity::DrawingIdentity};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use serde_json::{json, Value};
use store::os_store::original_edit::{ArtifactOriginalEditMessage, OriginalEditWireHeaders};

fn fixture() -> Value {
    serde_json::from_str(include_str!("🔣️.json")).unwrap()
}

fn mutation(value: Value) -> DrawingMutation {
    serde_json::from_value(value).unwrap()
}

fn image_gesture(f: &Value) -> (Vec<DrawingMutation>, Vec<DrawingMutation>) {
    let image = &f["image"];
    let (width, height) = (image["width"].as_u64().unwrap(), image["height"].as_u64().unwrap());
    let samples = vec![image["pixel"].clone(); (width * height) as usize];
    (
        vec![mutation(json!({"mutation":"importImageAsset","assetId":"photo","asset":{"width":width,"height":height,"samples":samples}}))],
        vec![mutation(json!({"mutation":"removeImageAsset","assetId":"photo"}))],
    )
}

fn paste_gesture(f: &Value) -> (Vec<DrawingMutation>, Vec<DrawingMutation>) {
    (0..f["paste"]["layers"].as_u64().unwrap())
        .map(|index| {
            let id = format!("pasted-{index}");
            let layer = create_drawing_shape_layer_rect(DrawingIdentity::admit(id.clone().into()).unwrap(), &id);
            (
                mutation(json!({"mutation":"createLayer","index":index,"layer":serde_json::to_value(&layer).unwrap()})),
                mutation(json!({"mutation":"deleteLayer","layerId":id})),
            )
        })
        .unzip()
}

fn edit(f: &Value, forwards: Vec<DrawingMutation>, inverse: Vec<DrawingMutation>, tool: Option<&str>) -> protocol::Edit<DrawingMutation> {
    let metadata = (0..forwards.len())
        .map(|row| {
            let mut meta = json!({"mutation_id":format!("edit#{row}"),"dependencies":if row==0{vec![]}else{vec![format!("edit#{}",row-1)]},"base_version":0,"author_id":f["actor"],"timestamp":{"actor":7,"physical_ms":9,"logical":row},"undo_policy":"SemanticUndo"});
            if let Some(tool) = tool {
                meta["transaction"] = json!({"id":"gesture","tool":tool});
            }
            meta
        })
        .collect::<Vec<_>>();
    let mut edit = protocol::Edit::<DrawingMutation>::from_value(json!({"id":"edit","actor":f["actor"],"line":"main","forwards":[],"inverse":inverse,"mutationMeta":metadata,"verb":"paste","sequenceNumber":0,"startedAt":"now"}).into()).unwrap();
    edit.forwards = forwards;
    edit
}

fn fund(demand: RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) }
}

fn publish(f: &Value, edit: protocol::Edit<DrawingMutation>) -> Result<usize, String> {
    let mut original = Some(Box::new(edit));
    let wire = super::drawing_history_wire(store::os_store::ArtifactOperationWire::canonical());
    let birth = ArtifactOriginalEditMessage::<DrawingMutation>::birth_demands();
    let (mut owner, _) = ArtifactOriginalEditMessage::admit(&mut original, wire, fund(birth)).unwrap().unwrap();
    let headers = OriginalEditWireHeaders { document: f["documentId"].as_str().unwrap(), schema: f["schema"].as_str().unwrap(), observed: None };
    let mut failure = None;
    for turn in 0..50_000_000usize {
        if owner.ready() {
            break;
        }
        let step = owner.demands(4096).and_then(|demand| fx(fund(demand), |effect| owner.advance(headers, effect)));
        if let Err(error) = step {
            failure = Some(error.to_string());
            break;
        }
        assert!(turn < 49_999_999, "precommit message writer stalled");
    }
    let outcome = match failure {
        Some(error) => Err(error),
        None => {
            let demand = owner.demands(4096).unwrap();
            let (edit, bytes, _) = owner.take(fund(demand)).unwrap().unwrap();
            let length = bytes.to_vec_owner().len();
            drop((edit, bytes));
            Ok(length)
        }
    };
    owner.begin_close();
    while !owner.terminal_is_empty() {
        let demand = owner.close_demands(4096).unwrap();
        fx(fund(demand), |effect| owner.close_step(4096, effect)).unwrap();
    }
    outcome
}

#[test]
fn real_codec_sizes_of_the_large_gestures() {
    let f = fixture();
    let image = image_gesture(&f).0[0].encode_op().unwrap().len();
    let pixels = (f["image"]["width"].as_u64().unwrap() * f["image"]["height"].as_u64().unwrap()) as usize;
    assert!(image >= pixels * f["image"]["minimumEncodedBytesPerPixel"].as_u64().unwrap() as usize);
    let (forwards, inverse) = paste_gesture(&f);
    let payload: usize = forwards.iter().chain(&inverse).map(|operation| operation.encode_op().unwrap().len()).sum();
    eprintln!("image operation bytes={image}; paste payload bytes={payload}; bound={}", f["batchMaximumBytes"]);
}

#[test]
fn placing_a_large_image_prepares_a_publishable_message() {
    let f = fixture();
    let (forwards, inverse) = image_gesture(&f);
    let tool = f["image"]["tool"].as_str().unwrap().to_owned();
    let outcome = publish(&f, edit(&f, forwards, inverse, Some(&tool)));
    assert!(outcome.is_ok(), "the whole image gesture faults before commit: {outcome:?}");
}

#[test]
fn pasting_a_thousand_layers_prepares_a_publishable_message() {
    let f = fixture();
    let (forwards, inverse) = paste_gesture(&f);
    let outcome = publish(&f, edit(&f, forwards, inverse, None));
    assert!(outcome.is_ok(), "the whole paste faults before commit: {outcome:?}");
}
