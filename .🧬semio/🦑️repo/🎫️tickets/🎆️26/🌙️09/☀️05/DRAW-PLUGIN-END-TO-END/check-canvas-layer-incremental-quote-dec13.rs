use quote::{CanvasLayerQuoteCursor,CanvasLayerQuoteStep};
fn verify(layer:CanvasLayer){
    let quote={let mut cursor=CanvasLayerQuoteCursor::new(&layer);let mut turns=0usize;loop{turns+=1;assert!(turns<100_000);match cursor.step().unwrap(){CanvasLayerQuoteStep::Pending=>{},CanvasLayerQuoteStep::Complete(quote)=>break quote}}};
    let mut owner=CanvasLayerRetirement::new(layer);let(mut items,mut bytes,mut depth)=(0usize,0usize,0usize);
    while !owner.is_empty(){let demand=owner.next_demand().unwrap();depth=depth.max(demand.maximum_depth);let(_,progress)=owner.close_step(demand).unwrap();items+=progress.copied_items;bytes+=progress.released_bytes;assert_eq!(progress.copied_bytes,0);}
    assert_eq!((quote.items,quote.release_bytes,quote.maximum_depth),(items,bytes,depth));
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
