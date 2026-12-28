use super::{GltfJson, JsonSubtree};
use semio_framework_pack_json::{JsonBorrowedSinkCursor, JsonWriteNode, JsonWriteSource};
use semio_framework_value::{NativeEncodeControl, RetainedCloneGrant, RetirementDemand};
use semio_framework_value_testing_admission::RetainedWorkPoll;

fn grant(d: RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth }
}

#[path = "../../../../../../../../../../../../🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🧪️tests/🧰️support/🔐️authorities/🦀️.rs"]
mod authorities;
use authorities::{Authorities, WORK};

struct Heap { requested_bytes: usize, released_bytes: usize }
fn observe_heap<R>(run: impl FnOnce() -> R) -> (R, Heap) {
    let (result, (requested_bytes, released_bytes)) = semio_framework_value_testing_allocator::observe_retirement_allocations(run);
    (result, Heap { requested_bytes, released_bytes })
}

struct SinkCloser<'o>{cursor:&'o mut JsonBorrowedSinkCursor,turn:semio_framework_value_testing_admission::OriginalSourceTurnIdentity}
impl semio_framework_value_testing_admission::OriginalEffectProducer for SinkCloser<'_>{
 type Output=semio_framework_value::RetainedCloneStep;type Failure=semio_framework_value::OriginalRetirementFailure;
 type Context<'turn,'source>=() where 'source:'turn;
 fn validate_context<'turn,'source>(&self,_:&())->Result<(),semio_framework_value::ValueError>where 'source:'turn{Ok(())}
 fn source_turn<'turn,'source>(&self,_:&())->Option<semio_framework_value_testing_admission::OriginalSourceTurnIdentity>where 'source:'turn{Some(self.turn)}
 fn receive<'r,'turn,'source>(&mut self,_:&mut (),effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:semio_framework_value_testing_admission::OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<semio_framework_value_testing_admission::OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,semio_framework_value::ValueError>where 'source:'turn{
  match self.cursor.close_step(effect){RetainedWorkPoll::Complete(turn)=>Ok(reply.complete(turn.result)),RetainedWorkPoll::Pending{..}=>Ok(reply.pending())}
 }
 fn recover<'r,'turn,'source>(&mut self,_:&mut (),_:&mut semio_framework_value::RetainedAllocationEffect<'_>,_:semio_framework_value_testing_admission::OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<semio_framework_value_testing_admission::OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,semio_framework_value::ValueError>where 'source:'turn{Err(semio_framework_value::ValueError::invariant("synchronous sink close has no pending action"))}
}
fn close(cursor:&mut JsonBorrowedSinkCursor){
 let mut payer=Authorities::new();let mut callback=|_|true;let mut control=semio_framework_value::NativeDecodeControl::new(1<<20,&mut callback);
 type Producer<'o>=semio_framework_value_testing_admission::OriginalEffectAuthority<SinkCloser<'o>>;
 let reply=Producer::transfer_reply_demand().expect("reply quote");let producer_quote=Producer::producer_transfer_demand().expect("producer quote");
 for _ in 0..65536{
  if cursor.terminal_is_empty(){return}
  let g=grant(cursor.close_demands(4096).unwrap());let turn=payer.turn.identity();
  let wide=RetainedCloneGrant{maximum_copy_bytes:g.maximum_copy_bytes+reply.copy_bytes+producer_quote.copy_bytes,maximum_capacity_bytes:g.maximum_capacity_bytes+reply.capacity_bytes+producer_quote.capacity_bytes,maximum_release_bytes:g.maximum_release_bytes+reply.release_bytes+producer_quote.release_bytes,maximum_depth:g.maximum_depth+reply.depth+producer_quote.depth,..g};
  let(answer,heap)=observe_heap(||payer.effect(&mut control,wide,WORK,|_,effect|{
   let mut authority=Some(semio_framework_value_testing_admission::OriginalEffectAuthority::new(SinkCloser{cursor:&mut*cursor,turn}));let mut action=None;
   assert!(authority.as_mut().unwrap().drive(&mut (),effect,&mut action).expect("sink close action"),"synchronous sink close stayed pending");
   let mut output=None;let paid=authority.as_mut().unwrap().transfer_reply_into(&(),&mut action,&mut output,effect).result.expect("reply").expect("reply admitted");
   let mut producer=None;let moved=Producer::transfer_producer(&mut authority,&(),&mut producer,effect).result.expect("producer").expect("producer admitted");producer.take();
   match output.expect("transferred sink close reply"){Ok(step)=>Ok(step.progress().checked_add(paid).and_then(|total|total.checked_add(moved)).expect("receipt")),Err(failure)=>Err(format!("{failure:?}"))}
  }));
  let p=match answer{Ok(progress)=>progress,Err(failure)=>panic!("sink close step refused: {failure}")};assert!(p.fits(RetainedCloneGrant{maximum_items:wide.maximum_items+2,..wide}));assert_eq!((heap.requested_bytes,heap.released_bytes),(p.retained_capacity_bytes,p.released_bytes));
 }
 panic!("borrowed sink frontier did not physically close")
}


fn from_json(value: serde_json::Value) -> GltfJson {
    match value {
        serde_json::Value::Null => GltfJson::Null,
        serde_json::Value::Bool(value) => GltfJson::Bool(value),
        serde_json::Value::Number(value) => GltfJson::Number(value.as_f64().unwrap()),
        serde_json::Value::String(value) => GltfJson::String(value),
        serde_json::Value::Array(values) => GltfJson::Array(values.into_iter().map(from_json).collect()),
        serde_json::Value::Object(values) => GltfJson::Object(values.into_iter().map(|(key, value)| (key, from_json(value))).collect()),
    }
}

fn encode_source<S: JsonWriteSource + ?Sized>(source: &S, page_size: usize) -> String {
    let mut cursor = JsonBorrowedSinkCursor::empty(16).unwrap();
    let mut observe = |_| true;
    let mut control = NativeEncodeControl::new(65536, &mut observe);
    let mut result = Vec::new();
    for _ in 0..65536 {
        if cursor.is_complete() { break; }
        let mut bytes = [0; 7];
        let output = &mut bytes[..page_size];
        let admission = grant(cursor.next_demands(output.len(), 4096).unwrap());
        let before = cursor.written_bytes();
        for denied in [
            RetainedCloneGrant { maximum_items: 0, ..admission },
            RetainedCloneGrant { maximum_copy_bytes: 0, ..admission },
            RetainedCloneGrant { maximum_depth: 0, ..admission },
        ] {
            let turn = cursor.step(source, output, denied, 1, &mut control);
            assert_eq!(turn.work, 0);
            assert_eq!(turn.result.unwrap().progress, Default::default());
            assert_eq!(cursor.written_bytes(), before);
        }
        let turn = cursor.step(source, output, admission, 1, &mut control);
        assert_eq!(turn.work, 1);
        let turn = turn.result.unwrap();
        assert!(turn.progress.fits(admission));
        result.extend_from_slice(&output[..turn.written_bytes]);
    }
    assert!(cursor.is_complete());
    close(&mut cursor);
    String::from_utf8(result).unwrap()
}

fn encode(value: &GltfJson, page_size: usize) -> String {
    encode_source(&JsonSubtree(value), page_size)
}

#[test]
fn actual_gltf_json_matches_neutral_oracle_on_bounded_pages() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in cases["cases"].as_array().unwrap() {
        let expected = case.as_str().unwrap();
        let parsed: serde_json::Value = serde_json::from_str(expected).unwrap();
        let value = from_json(parsed.clone());
        assert_eq!(serde_json::to_string(&parsed).unwrap(), expected);
        for page_size in [1, 2, 7] {
            assert_eq!(encode(&value, page_size), expected);
        }
    }
}

#[test]
fn actual_ordered_entries_and_borrowed_text_are_preserved() {
    let value = GltfJson::Object(vec![
        ("z".into(), GltfJson::Null),
        ("a".into(), GltfJson::Array(vec![GltfJson::String("雪".into()), GltfJson::Bool(false)])),
        ("z".into(), GltfJson::Number(1.25)),
    ]);
    let source = JsonSubtree(&value);
    let GltfJson::Object(entries) = &value else { unreachable!() };
    let GltfJson::Array(values) = &entries[1].1 else { unreachable!() };
    let GltfJson::String(original) = &values[0] else { unreachable!() };
    let JsonWriteNode::String(view) = source.node_at_path(&[1, 0]).unwrap() else { panic!("text expected") };
    assert_eq!(view.as_ptr(), original.as_ptr());
    assert_eq!(source.object_key_at_path(&[], 2).unwrap(), "z");
    assert!(source.node_at_path(&[3]).is_err());
    assert_eq!(encode(&value, 1), r#"{"z":null,"a":["雪",false],"z":1.25}"#);
}

#[test]
fn typed_asset_matches_value_serializer_and_neutral_json() {
    use super::asset::AssetSource;
    use crate::standards::v2_0::subsets::any::schema::snapshot::GltfAsset;

    let full = GltfAsset {
        version: "2.0".into(),
        generator: Some("snow 雪".into()),
        copyright: Some(String::new()),
        min_version: Some("2.0".into()),
        extensions: Some(GltfJson::Object(vec![("vendor".into(), GltfJson::Array(vec![
            GltfJson::Null, GltfJson::Object(vec![("enabled".into(), GltfJson::Bool(true))]),
        ]))])),
        extras: Some(GltfJson::Null),
    };
    let assets = [
        GltfAsset::default(),
        GltfAsset { min_version: Some("2.0".into()), extras: Some(GltfJson::Null), ..GltfAsset::default() },
        full,
    ];
    let vectors: serde_json::Value = serde_json::from_str(include_str!("🪪️asset.json")).unwrap();
    for (asset, expected) in assets.iter().zip(vectors["cases"].as_array().unwrap()) {
        let expected = expected.as_str().unwrap();
        let independent: serde_json::Value = serde_json::from_str(expected).unwrap();
        assert_eq!(independent, serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(asset)).unwrap());
        for page in [1, 2, 7] {
            let actual = encode_source(&AssetSource(asset), page);
            assert_eq!(actual, expected);
            assert_eq!(actual, semio_framework_pack_json::to_json_string(asset));
        }
    }
}

#[test]
fn typed_asset_all_optional_field_combinations_match_value_projection() {
    use super::asset::AssetSource;
    use crate::standards::v2_0::subsets::any::schema::snapshot::GltfAsset;

    for mask in 0..32 {
        let asset = GltfAsset {
            version: "2.0".into(),
            generator: (mask & 1 != 0).then(|| "gen".into()),
            copyright: (mask & 2 != 0).then(String::new),
            min_version: (mask & 4 != 0).then(|| "2.0".into()),
            extensions: (mask & 8 != 0).then(|| GltfJson::Object(vec![("vendor".into(), GltfJson::Bool(true))])),
            extras: (mask & 16 != 0).then_some(GltfJson::Null),
        };
        let expected = semio_framework_pack_json::to_json_string(&asset);
        let actual = encode_source(&AssetSource(&asset), 2);
        assert_eq!(actual, expected, "optional-field mask {mask}");
        let parsed: serde_json::Value = serde_json::from_str(&actual).unwrap();
        assert_eq!(parsed["version"], "2.0");
        assert_eq!(parsed.get("minVersion").is_some(), mask & 4 != 0);
        assert_eq!(parsed.get("extras").is_some(), mask & 16 != 0);
    }
}

#[path = "📷️camera.rs"]
mod camera;

#[path = "🧬️morph.rs"]
mod morph;

#[path = "🔺️primitive.rs"]
mod primitive;

#[path = "📦️paid-glb.rs"]
mod paid_glb;

#[path = "🌐️uri.rs"]
mod uri;
