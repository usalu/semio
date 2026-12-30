use std::{sync::{Arc,atomic::{AtomicUsize,Ordering::Relaxed}},collections::HashMap};
static HASHES:AtomicUsize=AtomicUsize::new(0);
pub struct SearchHit {object:Arc<str>,offset:usize}
type OverlayLayer=(String,[f64;4],[f64;4]);
fn rect_segments(x:f64,y:f64,w:f64,h:f64)->[f64;4]{[x,y,w,h]}
macro_rules! json {
 ({ "id": $id:expr, "segments": $segments:expr, "fill": { "color": $color:expr } }) => {
   ($id,$segments,$color)
 };
}
fn rect(address:&str)->Option<[f64;4]>{
 (address!="absent").then_some([7.,3.,0.5,-1.])
}
fn control(rows:&[(&str,usize,usize)],active:Option<usize>,expected:&[(&str,bool)]){
 let mut addresses: HashMap<(&str, usize), Arc<str>> = HashMap::new();
 let hits=rows.iter().map(|&(s,offset,group)|SearchHit{object:addresses.entry((s,group)).or_insert_with(||Arc::from(s)).clone(),offset}).collect::<Vec<_>>();
 let base=old::highlight_hits(&hits,active,rect);
 let next=highlight_hits(&hits,active,rect);
 assert_eq!(base,next);
 let actual=next.iter().map(|(key,geometry,color)|{assert_eq!(*geometry,[7.,3.,1.,1.]);(key.as_str(),color[1]==0.55)}).collect::<Vec<_>>();
 assert_eq!(actual,expected);
}
fn main(){
 CONTROL_VECTORS
 let repeated=40_000;
 let address=Arc::from("page/long-visible-stable-text-source-glyph-address");
 let hits=(0..repeated).map(|offset|SearchHit{object:Arc::clone(&address),offset}).collect::<Vec<_>>();
 let measure=|operation: fn(&[SearchHit], Option<usize>, fn(&str)->Option<[f64;4]>)->Vec<OverlayLayer>|{
  HASHES.store(0,Relaxed);
  let output=operation(&hits,Some(repeated-1),rect);
  (output,HASHES.load(Relaxed))
 };
 let base=measure(old::highlight_hits);
 let next=measure(highlight_hits);
 assert_eq!(base.0,next.0);
 assert_eq!((base.1,next.1),(repeated,1));
 println!("same layers; logical hash lookups {} → {}",base.1,next.1);
}
