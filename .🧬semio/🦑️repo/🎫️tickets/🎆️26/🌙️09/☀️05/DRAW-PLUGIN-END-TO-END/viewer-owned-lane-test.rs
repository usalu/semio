//! 🧪 Interface-shaped executable for the candidate lane.
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_draw_drawing_scene;
extern crate self as semio_ui_contract;
extern crate self as semio_plugin;
#[path="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🪪️identity/🦀️.rs"] pub mod identity;
pub mod window_resource { pub const WINDOW_RESOURCE_MAX_BYTES:usize=7; }
pub fn canvas2d_borrowed_page_segment_limit()->usize{100}
pub trait ScenePageSegment { fn start(&self)->usize; fn end(&self)->usize; fn digest(&self)->u64; }
#[macro_export] macro_rules! artifact_retire_leaf {($t:ty)=>{impl $crate::retirement::RetireOwned for $t{type RetirementCursor=();fn retirement_seed(self){}fn controlled_retirement_supported()->bool{true}}};}
pub mod retirement {pub trait RetireOwned{type RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor;fn controlled_retirement_supported()->bool;}impl<T> RetireOwned for (String,Vec<T>){type RetirementCursor=();fn retirement_seed(self){}fn controlled_retirement_supported()->bool{true}}}
#[derive(Clone,Copy,Default)]pub struct RetainedCloneGrant{pub maximum_items:usize,pub maximum_depth:usize,pub maximum_copy_bytes:usize}
#[derive(Default)]pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize}
pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
pub struct RetainedWorkOutcome{pub result:Result<RetainedCloneStep,ValueError>,pub work:u128}
#[derive(Debug)]pub struct ValueError;pub enum ValueRefusalKind{InvariantViolated}impl ValueError{pub fn literal(_:ValueRefusalKind,_:&str)->Self{Self}}
#[path="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/viewer-owned-lane.rs"]mod lane;
fn fold(s:&str)->u64{s.bytes().fold(0xcbf2_9ce4_8422_2325,|h,b|(h^u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3))}
fn main(){
 let source=identity::SceneIdentity{instance:1,base:2,generation:3,revision:[4;32]};let grant=RetainedCloneGrant{maximum_items:1,maximum_depth:1,maximum_copy_bytes:usize::MAX};
 let text="abcdef🔑ghijk".to_string();let capacity=text.len().div_ceil(4);let (mut owner,_)=lane::OwnedLane::admit(source,7,text.clone(),Vec::with_capacity(capacity),grant).ok().unwrap();
 assert!(owner.view(source,7).is_none());assert_eq!(owner.step(source,7,0,grant).work,0);assert!(owner.step(source,8,1,grant).result.is_err());
 while !owner.ready(){assert!(owner.step(source,7,3,grant).result.is_ok())}let view=owner.view(source,7).unwrap();assert_eq!(view.lane,text);assert_eq!(view.digest,fold(&text));let mut at=0;for segment in view.segments{assert_eq!(segment.start,at);assert_eq!(segment.digest,fold(&text[segment.start..segment.end]));at=segment.end}assert_eq!(at,text.len());assert!(owner.view(source,8).is_none());
 let (payload,segments)=owner.into_parts();assert_eq!(payload,text);assert!(segments.len()>1);
}
