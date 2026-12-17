use projection::{CanvasLayerProjection,CanvasLayerProjectionStep};
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant, receive_original_retained_work};
use semio_framework_value::{DslValue,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,ValueError,retirement::controlled::ControlledRetirement};
const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
fn retire<T:semio_framework_value::retirement::RetireOwned>(job:&mut OriginalJobFixtureCaller,mut owner:ControlledRetirement<T>){for _ in 0..10000{if owner.terminal_is_empty(){return}job.turn(STOCK,|cx|{let Some((poll,_))=cx.with_original_effect(STOCK,|_,effect|owner.step(1024,effect))? else{return Ok(())};if let RetainedWorkPoll::Complete(turn)=poll{receive_original_retained_work(cx,turn)?;}Ok(())}).unwrap()}panic!("retirement stalled")}
fn run(fields:Vec<(String,DslValue)>)->(CanvasLayer,CanvasLayerProjectionStep){
 let mut job=OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),STOCK,||Some(0),u64::MAX,1<<22);
 let mut input=ControlledRetirement::retain(DslValue::Object(fields));let mut target=job.turn(STOCK,|cx|{let Some((result,work))=cx.with_original_effect(STOCK,|_,effect|CanvasLayerProjection::new_target(effect))? else{panic!()};let (target,receipt)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(receipt)),work})?;Ok(target)}).unwrap();let mut projection=CanvasLayerProjection::new();
 let short=RetainedCloneGrant{maximum_copy_bytes:0,..STOCK};job.turn(short,|cx|{let Some((result,work))=cx.with_original_effect(short,|_,effect|projection.step(&mut input,&mut target,effect))? else{panic!()};let (state,receipt)=result?;assert_eq!(state,CanvasLayerProjectionStep::Pending);assert_eq!(receipt,Default::default());assert_eq!(work,0);Ok(())}).unwrap();
 let state=loop{let state=job.turn(STOCK,|cx|{let Some((result,work))=cx.with_original_effect(STOCK,|_,effect|projection.step(&mut input,&mut target,effect))? else{panic!()};let (state,receipt)=result?;receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(receipt)),work})?;Ok(state)}).unwrap();if state!=CanvasLayerProjectionStep::Pending{break state}};
 retire(&mut job,input);job.retire(STOCK);(target,state)
}
#[test]
fn peer_path_visibility_and_empty_group_match_serde() {
 let raw=r#"{"kind":"path","id":"p1","visible":false,"groups":[],"segments":[]}"#;
 let expected:CanvasLayer=serde_json::from_str(raw).unwrap();
 let (got,state)=run(vec![("kind".into(),DslValue::String("path".into())),("id".into(),DslValue::String("p1".into())),("visible".into(),DslValue::Bool(false)),("groups".into(),DslValue::Array(vec![])),("segments".into(),DslValue::Array(vec![]))]);
 assert_eq!(state,CanvasLayerProjectionStep::Complete);assert_eq!((&got.kind,&got.id,got.visible,got.groups.len(),got.segments.as_ref().map(Vec::len)),(&expected.kind,&expected.id,expected.visible,expected.groups.len(),expected.segments.as_ref().map(Vec::len)));
}
#[test]
fn peer_nonempty_group_matches_serde() {
 let raw=r#"{"kind":"path","id":"p1","visible":false,"groups":[{"id":"g","opacity":0.5,"blendMode":"multiply"}],"segments":[{"kind":"move","to":[1,2]},{"kind":"arc","to":[3,4],"rx":2,"ry":3,"largeArc":true,"sweep":false}]}"#;
 let expected:CanvasLayer=serde_json::from_str(raw).unwrap();
 let group=DslValue::Object(vec![("id".into(),DslValue::String("g".into())),("opacity".into(),DslValue::float(0.5)),("blendMode".into(),DslValue::String("multiply".into()))]);
 let pair=|a,b|DslValue::Array(vec![DslValue::float(a),DslValue::float(b)]);
 let segments=vec![DslValue::Object(vec![("kind".into(),DslValue::String("move".into())),("to".into(),pair(1.,2.))]),DslValue::Object(vec![("kind".into(),DslValue::String("arc".into())),("to".into(),pair(3.,4.)),("rx".into(),DslValue::float(2.)),("ry".into(),DslValue::float(3.)),("largeArc".into(),DslValue::Bool(true)),("sweep".into(),DslValue::Bool(false))])];
 let (got,state)=run(vec![("kind".into(),DslValue::String("path".into())),("id".into(),DslValue::String("p1".into())),("visible".into(),DslValue::Bool(false)),("groups".into(),DslValue::Array(vec![group])),("segments".into(),DslValue::Array(segments))]);
 assert_eq!(state,CanvasLayerProjectionStep::Complete);assert_eq!(got.groups,expected.groups);assert_eq!(got.segments,expected.segments);assert_eq!(got.kind,expected.kind);assert_eq!(got.visible,expected.visible);
}
#[test]
fn unsupported_and_invalid_do_not_complete(){
 let (_,result)=run(vec![("groups".into(),DslValue::Array(vec![DslValue::Null]))]);assert_eq!(result,CanvasLayerProjectionStep::Invalid);
 let (_,result)=run(vec![("visible".into(),DslValue::String("no".into()))]);assert_eq!(result,CanvasLayerProjectionStep::Invalid);
 let (_,result)=run(vec![("id".into(),DslValue::String("one".into())),("id".into(),DslValue::String("two".into()))]);assert_eq!(result,CanvasLayerProjectionStep::Invalid);
 let (_,result)=run(vec![("gumball".into(),DslValue::Object(vec![("active".into(),DslValue::Bool(true))]))]);assert_eq!(result,CanvasLayerProjectionStep::Invalid);
}
#[test]
fn typed_gumball_matches_peer_serde(){
 let raw=r#"{"gumball":{"active":true,"liveDispatch":true,"gestureActions":{"translate":"move","rotate":"rotate","scale":"size","abort":"stop"},"pivotLayer":[1,2],"modelToLayer":{"scale":[2,3],"offset":[4,5]},"bodies":[[0,1,2,3]],"selectionIds":["a","b"],"config":{"moveAxes":true,"rotate":true,"scaleAxes":false,"scaleUniform":true}}}"#;
 let expected:CanvasLayer=serde_json::from_str(raw).unwrap();let numbers=|v:&[f64]|DslValue::Array(v.iter().copied().map(DslValue::float).collect());
 let actions=DslValue::Object(vec![("translate".into(),DslValue::String("move".into())),("rotate".into(),DslValue::String("rotate".into())),("scale".into(),DslValue::String("size".into())),("abort".into(),DslValue::String("stop".into()))]);
 let model=DslValue::Object(vec![("scale".into(),numbers(&[2.,3.])),("offset".into(),numbers(&[4.,5.]))]);
 let config=DslValue::Object(vec![("moveAxes".into(),DslValue::Bool(true)),("rotate".into(),DslValue::Bool(true)),("scaleAxes".into(),DslValue::Bool(false)),("scaleUniform".into(),DslValue::Bool(true))]);
 let meta=DslValue::Object(vec![("active".into(),DslValue::Bool(true)),("liveDispatch".into(),DslValue::Bool(true)),("gestureActions".into(),actions),("pivotLayer".into(),numbers(&[1.,2.])),("modelToLayer".into(),model),("bodies".into(),DslValue::Array(vec![numbers(&[0.,1.,2.,3.])])),("selectionIds".into(),DslValue::Array(vec![DslValue::String("a".into()),DslValue::String("b".into())])),("config".into(),config)]);
 let (got,state)=run(vec![("gumball".into(),meta)]);assert_eq!(state,CanvasLayerProjectionStep::Complete);assert_eq!(got.gumball,expected.gumball);
}
#[test]
fn compound_clip_paths_match_peer_serde(){
 let raw=r#"{"clipPaths":[{"segments":[{"kind":"move","to":[1,2]},{"kind":"line","to":[3,4]}],"fillRule":"nonzero"}]}"#;
 let expected:CanvasLayer=serde_json::from_str(raw).unwrap();let pair=|a,b|DslValue::Array(vec![DslValue::float(a),DslValue::float(b)]);let segment=|kind:&str,a,b|DslValue::Object(vec![("kind".into(),DslValue::String(kind.into())),("to".into(),pair(a,b))]);
 let clip=DslValue::Object(vec![("segments".into(),DslValue::Array(vec![segment("move",1.,2.),segment("line",3.,4.)])),("fillRule".into(),DslValue::String("nonzero".into()))]);
 let (got,state)=run(vec![("clipPaths".into(),DslValue::Array(vec![clip]))]);assert_eq!(state,CanvasLayerProjectionStep::Complete);let a=got.clip_paths.unwrap();let b=expected.clip_paths.unwrap();assert_eq!(a.len(),b.len());assert_eq!(a[0].segments,b[0].segments);assert_eq!(a[0].fill_rule,b[0].fill_rule);
}
#[test]
fn gradient_fill_stops_match_peer_serde(){
 let raw=r#"{"fill":{"kind":"linear","color":[1,0,0,1],"x1":1,"y1":2,"x2":3,"y2":4,"stops":[{"offset":0,"color":[1,0,0,1]},{"offset":1,"color":[0,0,1,1]}]}}"#;
 let expected:CanvasLayer=serde_json::from_str(raw).unwrap();let numbers=|v:&[f64]|DslValue::Array(v.iter().copied().map(DslValue::float).collect());
 let stop=|offset,color:&[f64]|DslValue::Object(vec![("offset".into(),DslValue::float(offset)),("color".into(),numbers(color))]);
 let fill=DslValue::Object(vec![("kind".into(),DslValue::String("linear".into())),("color".into(),numbers(&[1.,0.,0.,1.])),("x1".into(),DslValue::float(1.)),("y1".into(),DslValue::float(2.)),("x2".into(),DslValue::float(3.)),("y2".into(),DslValue::float(4.)),("stops".into(),DslValue::Array(vec![stop(0.,&[1.,0.,0.,1.]),stop(1.,&[0.,0.,1.,1.])]))]);
 let (got,state)=run(vec![("fill".into(),fill)]);assert_eq!(state,CanvasLayerProjectionStep::Complete);let a=got.fill.unwrap();let b=expected.fill.unwrap();assert_eq!((&a.kind,&a.color,a.x1,a.y1,a.x2,a.y2),(&b.kind,&b.color,b.x1,b.y1,b.x2,b.y2));assert_eq!(a.stops.iter().map(|s|(s.offset,&s.color)).collect::<Vec<_>>(),b.stops.iter().map(|s|(s.offset,&s.color)).collect::<Vec<_>>());
}
#[test]
fn unsupported_after_group_retains_and_closes_partial_layer(){
 let group=DslValue::Object(vec![("id".into(),DslValue::String("long group id".into())),("opacity".into(),DslValue::float(0.5)),("blendMode".into(),DslValue::String("multiply".into()))]);
 let segment=DslValue::Object(vec![("kind".into(),DslValue::String("move".into())),("to".into(),DslValue::Array(vec![DslValue::float(1.),DslValue::float(2.)]))]);
 let (target,state)=run(vec![("kind".into(),DslValue::String("path".into())),("groups".into(),DslValue::Array(vec![group])),("segments".into(),DslValue::Array(vec![segment])),("unhandled".into(),DslValue::String("held".into()))]);
 assert_eq!(state,CanvasLayerProjectionStep::Unsupported);assert_eq!(target.groups.len(),1);assert_eq!(target.segments.as_ref().unwrap().len(),1);
 let mut owner=layer_retirement::CanvasLayerRetirement::new(target);let mut turns=0;
 while !owner.is_empty(){let demand=owner.next_demand().unwrap();let (_,refused)=owner.close_step(RetainedCloneGrant::default()).unwrap();assert_eq!(refused.copied_items,0);let (_,receipt)=owner.close_step(demand).unwrap();assert_eq!(receipt.released_bytes,demand.maximum_release_bytes);turns+=1;assert!(turns<100)}assert!(turns>4);
}
#[test]
fn original_record_flows_from_strict_grammar_into_typed_projection(){
 use canvas_record_cursor::{CanvasRecordCursor,CanvasRecordLayout,CanvasRecordStep};
 use bridge::{CanvasBorrowedRecordGrammar,CanvasRecordGrammarStep};
 use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
 let raw=r#"{"kind":"path","id":"p1","name":"Path","x":3,"y":4,"width":12,"height":7,"x0":null,"y0":2,"x1":8,"y1":9,"role":"shape","utility":"select","visible":false,"opacity":0.8,"blendMode":"screen","selected":true,"fillRule":"nonzero","stroke":{"color":[1,0.5,0,1],"width":2,"dash":[3,4],"dashOffset":1,"miterLimit":4,"cap":"round","join":"bevel","screenSpace":true},"image":{"assetId":"asset","src":"data:x","width":20,"height":30},"text":{"content":"hello","size":12,"fontFamily":"Anta"},"points":[[1,2],[3,4]],"seams":[0,255],"transform":[1,0,0,1,2,3],"clipRect":[0,1,8,9],"clipPolygons":[[[0,0],[1,0],[1,1],[0,1]]],"groups":[{"id":"g","opacity":0.5,"blendMode":"multiply"}],"segments":[{"kind":"move","to":[1,2]}]}"#;
 let owned=raw.replace("\"kind\":\"path\",",r#""gumball":{"active":true,"pivotLayer":[1,2],"selectionIds":["a"],"config":{"moveAxes":true,"rotate":false,"scaleAxes":true,"scaleUniform":false}},"kind":"path","#);let raw=owned.as_str();
 let expected:CanvasLayer=serde_json::from_str(raw).unwrap();let mut job=OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),STOCK,||Some(0),u64::MAX,1<<22);
 let mut scan=CanvasRecordCursor::new(CanvasRecordLayout::SnapshotPage,7,raw.len(),128);
 let span=loop{let step=job.turn(STOCK,|cx|{let Some((result,work))=cx.with_original_effect(STOCK,|_,effect|scan.step(7,raw.as_bytes(),effect))? else{panic!()};let (step,receipt)=result?;receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(receipt)),work})?;Ok(step)}).unwrap();if let CanvasRecordStep::Record(span)=step{break span}};
 let mut grammar=job.turn(STOCK,|cx|{let Some((result,work))=cx.with_original_effect(STOCK,|_,effect|CanvasBorrowedRecordGrammar::begin(span,effect))? else{panic!()};let (owner,receipt)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(receipt)),work})?;Ok(owner)}).unwrap();
 let mut accept=|_|true;let mut control=NativeDecodeControl::new(STOCK.maximum_capacity_bytes,&mut accept);
 loop{let state=job.turn(STOCK,|cx|{let Some((result,work))=cx.with_original_effect(STOCK,|_,effect|grammar.step(7,raw.as_bytes(),3,&mut control,effect))? else{panic!()};let (state,receipt)=result?;receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(receipt)),work})?;Ok(state)}).unwrap();match state{CanvasRecordGrammarStep::Pending=>{},CanvasRecordGrammarStep::Value=>break,_=>panic!()}}
 let mut input=job.turn(STOCK,|cx|{let Some((result,work))=cx.with_original_effect(STOCK,|_,effect|grammar.take_value(effect))? else{panic!()};let (owner,receipt)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(receipt)),work})?;Ok(owner)}).unwrap();
 let parser=job.turn(STOCK,|cx|{let Some((result,work))=cx.with_original_effect(STOCK,|_,effect|grammar.take_parser(effect))? else{panic!()};let (owner,receipt)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(receipt)),work})?;Ok(owner)}).unwrap();
 let mut target=job.turn(STOCK,|cx|{let Some((result,work))=cx.with_original_effect(STOCK,|_,effect|CanvasLayerProjection::new_target(effect))? else{panic!()};let (target,receipt)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(receipt)),work})?;Ok(target)}).unwrap();let mut projection=CanvasLayerProjection::new();
 loop{let state=job.turn(STOCK,|cx|{let Some((result,work))=cx.with_original_effect(STOCK,|_,effect|projection.step(&mut input,&mut target,effect))? else{panic!()};let (state,receipt)=result?;receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(receipt)),work})?;Ok(state)}).unwrap();match state{CanvasLayerProjectionStep::Pending=>{},CanvasLayerProjectionStep::Complete=>break,_=>panic!()}}
 assert_eq!(target.gumball,expected.gumball);assert_eq!(target.groups,expected.groups);assert_eq!(target.segments,expected.segments);let a=target.stroke.as_ref().unwrap();let b=expected.stroke.as_ref().unwrap();assert_eq!((&a.color,a.width,&a.dash,a.dash_offset,a.miter_limit,&a.cap,&a.join,a.screen_space),(&b.color,b.width,&b.dash,b.dash_offset,b.miter_limit,&b.cap,&b.join,b.screen_space));let a=target.image.as_ref().unwrap();let b=expected.image.as_ref().unwrap();assert_eq!((&a.asset_id,&a.src,a.width,a.height),(&b.asset_id,&b.src,b.width,b.height));let a=target.text.as_ref().unwrap();let b=expected.text.as_ref().unwrap();assert_eq!((&a.content,a.size,a.font_family),(&b.content,b.size,b.font_family));assert_eq!((&target.points,&target.seams,&target.transform,target.clip_rect,&target.clip_polygons),(&expected.points,&expected.seams,&expected.transform,expected.clip_rect,&expected.clip_polygons));assert_eq!((&target.name,target.x,target.y,target.width,target.height,target.x0,target.y0,target.x1,target.y1),(&expected.name,expected.x,expected.y,expected.width,expected.height,expected.x0,expected.y0,expected.x1,expected.y1));assert_eq!((&target.role,&target.utility,target.visible,target.opacity,&target.blend_mode,target.selected,&target.fill_rule),(&expected.role,&expected.utility,expected.visible,expected.opacity,&expected.blend_mode,expected.selected,&expected.fill_rule));retire(&mut job,input);retire(&mut job,parser);job.retire(STOCK);
}
