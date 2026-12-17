use quote::{CanvasLayerQuoteCursor,CanvasLayerQuoteStep,CanvasLayerQuote};
fn verify(mut layer:CanvasLayer){
 let q={let mut cursor=CanvasLayerQuoteCursor::new(&layer);let mut turns=0;loop{turns+=1;assert!(turns<100_000);match cursor.step_paid(|| Ok::<bool, ()>(true)).unwrap() { quote::CanvasLayerPaidQuoteStep::Advanced(result) => match result.unwrap(){CanvasLayerQuoteStep::Pending=>{},CanvasLayerQuoteStep::Complete(q)=>break q}, quote::CanvasLayerPaidQuoteStep::Blocked => panic!("paid")}}};
 let groups=std::mem::take(&mut layer.groups);let path=layer.segments.take().unwrap_or_default();let text=layer.text.take();
 let mut residual=CanvasLayerRetirement::new(layer);let(mut items,mut bytes,mut depth)=(0,0,0);
 while !residual.is_empty(){let d=residual.next_demand().unwrap();depth=depth.max(d.maximum_depth);let(_,p)=residual.close_step(d).unwrap();items+=p.copied_items;bytes+=p.released_bytes;}
 assert_eq!(q.residual,CanvasLayerQuote{items,release_bytes:bytes,maximum_depth:depth});
 let mut groups=groups_retire::CanvasGroupListRetirement::new(groups);let(mut items,mut bytes,mut depth)=(0,0,0);
 while !groups.is_empty(){let d=groups.next_demand().unwrap();depth=depth.max(d.maximum_depth);let(_,p)=groups.close_step(d).unwrap();items+=p.copied_items;bytes+=p.released_bytes;}
 assert_eq!(q.groups,CanvasLayerQuote{items,release_bytes:bytes,maximum_depth:depth});
 let mut path=field_retire::CanvasVectorRetirement::new(path);let(mut items,mut bytes,mut depth)=(0,0,0);
 while !path.is_empty(){let d=path.next_demand().unwrap();depth=depth.max(d.maximum_depth);let(_,p)=path.close_step(d).unwrap();items+=p.copied_items;bytes+=p.released_bytes;}
 assert_eq!(q.path,CanvasLayerQuote{items,release_bytes:bytes,maximum_depth:depth});
 let mut text=field_retire::CanvasTextRetirement::new(text);let(mut items,mut bytes,mut depth)=(0,0,0);
 while !text.is_empty(){let d=text.next_demand();depth=depth.max(d.maximum_depth);let(_,p)=text.close_step(d);items+=p.copied_items;bytes+=p.released_bytes;}
 assert_eq!(q.text,CanvasLayerQuote{items,release_bytes:bytes,maximum_depth:depth});
}
#[test] fn exact_quote_matches_real_retirement_for_mixed_wire_fields(){
 let json=r#"{"kind":"rect","id":"a","name":"name","dataUrl":"data:a","role":"content","utility":"select","blendMode":"normal","fillRule":"evenodd","groups":[{"id":"g","opacity":1.0,"blendMode":"normal"},{"id":"h","opacity":0.7,"blendMode":"multiply"}],"points":[[0,1],[2,3]],"seams":[1,0],"transform":[1,2],"clipPolygons":[[[0,0],[1,0],[1,1],[0,1]]],"segments":[{"kind":"line","to":[1,2]},{"kind":"move"}],"fill":{"kind":"solid","color":[1,2],"stops":[{"offset":0,"color":[1,2,3]},{"offset":1,"color":[4]}]},"stroke":{"color":[1,2],"dash":[1,2],"cap":"round","join":"miter"},"clipPaths":[{"segments":[{"kind":"move"},{"kind":"line"}],"fillRule":"evenodd"},{"segments":[],"fillRule":"nonzero"}],"image":{"assetId":"asset","src":"data:a"},"text":{"content":"hello","fontFamily":"Anta"},"gumball":{"active":true,"liveDispatch":true,"gestureActions":{"translate":"t","rotate":"r","scale":"s","abort":"a"},"pivotLayer":[0,0],"bodies":[[1,2,3,4]],"selectionIds":["id-a","id-b"],"config":{"moveAxes":true,"rotate":true,"scaleAxes":true,"scaleUniform":true}}}"#;
 let mut layer:CanvasLayer=serde_json::from_str(json).unwrap();assert!(matches!(&layer.gumball,CanvasGumballValue::Valid(_)));layer.groups[0].id.reserve(30);layer.points.as_mut().unwrap().reserve(7);layer.clip_paths.as_mut().unwrap()[1].segments.reserve(8);verify(layer);
}
#[test] fn exact_quote_handles_empty_and_reserved_vectors(){let mut empty:CanvasLayer=serde_json::from_str("{}").unwrap();empty.kind=String::with_capacity(64);empty.points=Some(Vec::with_capacity(17));empty.groups=Vec::with_capacity(4);verify(empty);let empty:CanvasLayer=serde_json::from_str("{}").unwrap();verify(empty);}
#[test] fn exact_quote_handles_many_nested_records(){for n in 0..24 {let groups=(0..n).map(|i|serde_json::json!({"id":format!("group-{i}"),"opacity":1.0,"blendMode":"normal"})).collect::<Vec<_>>();let clips=(0..n).map(|i|serde_json::json!({"segments":[{"kind":format!("m-{i}")},{"kind":"line"}],"fillRule":"evenodd"})).collect::<Vec<_>>();let value=serde_json::json!({"kind":"x","groups":groups,"clipPaths":clips});let layer:CanvasLayer=serde_json::from_value(value).unwrap();verify(layer);}}

#[test] fn painter_wrapper_quote_is_checked_and_keeps_release_and_depth(){
 let q=quote::CanvasLayerQuote{items:7,release_bytes:234,maximum_depth:4};
 let batch=q.painter_batch(13).unwrap();
 assert_eq!((batch.copied_items,batch.copied_bytes,batch.work_units,batch.release_bytes,batch.maximum_depth),(14,91,7,234,4));
 assert!(quote::CanvasLayerQuote{items:usize::MAX,release_bytes:0,maximum_depth:1}.painter_batch(1).is_err());
 assert!(q.painter_batch(usize::MAX).is_err());
}

#[test] fn split_empty_allocations_and_text_terminals() {
 let mut layer:CanvasLayer=serde_json::from_str(r#"{"text":{"content":"","fontFamily":"Anta"},"segments":[]}"#).unwrap();
 layer.segments.as_mut().unwrap().reserve(4);layer.groups.reserve(5);layer.text.as_mut().unwrap().content=Some(String::with_capacity(19));verify(layer);
 let layer:CanvasLayer=serde_json::from_str(r#"{"text":{"fontFamily":"Anta"}}"#).unwrap();verify(layer);
}

#[test] fn paid_progress_never_visits_a_refused_turn(){
 let layer:CanvasLayer=serde_json::from_str("{}").unwrap();let mut cursor=CanvasLayerQuoteCursor::new(&layer);
 assert_eq!(cursor.step_paid(||Ok::<bool,()>(false)).unwrap(),quote::CanvasLayerPaidQuoteStep::Blocked);
 assert!(cursor.step_paid(||Err::<bool,_>("refused")).is_err());
 let mut reference=CanvasLayerQuoteCursor::new(&layer);let mut charged=0;
 loop {
  let expected=reference.step_paid(||Ok::<bool,()>(true)).unwrap();
  let actual=cursor.step_paid(||{charged+=1;Ok::<bool,()>(true)}).unwrap();
  assert_eq!(actual,expected);
  if matches!(actual,quote::CanvasLayerPaidQuoteStep::Advanced(Ok(CanvasLayerQuoteStep::Complete(_)))) {break}
  assert!(charged<100);
 }
 assert!(charged>0);
}
