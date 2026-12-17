"""🧪 Exercise actual layer retirement code with shape-equivalent native fixtures."""
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
implementation = (ticket / 'canvas-layer-retirement-dec13.rs').read_text().split('\n', 1)[1]
stub = '''
extern crate self as semio_framework_job; extern crate self as serde_json;
#[derive(Clone,Copy,Default)] pub struct RetainedCloneGrant {pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize,pub maximum_depth:usize}
#[derive(Default)] pub struct RetainedCloneProgress {pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}
pub enum Value {Null,Bool(bool),Number(i64),String(String),Array(Vec<Value>),Object(std::collections::BTreeMap<String,Value>)}
pub mod canvas2d_paint {pub struct ScenePathSegment{pub kind:String}}
pub struct CanvasGroup {pub id:String,pub blend_mode:String,pub opacity:f32}
pub struct CanvasGradientStopJson {pub color:Option<Vec<f64>>}
pub struct CanvasFillJson {pub kind:Option<String>,pub color:Option<Vec<f64>>,pub stops:Vec<CanvasGradientStopJson>}
pub struct CanvasStrokeJson {pub color:Option<Vec<f64>>,pub dash:Option<Vec<f64>>,pub cap:Option<String>,pub join:Option<String>}
pub struct CanvasImageFieldJson {pub asset_id:Option<String>,pub src:Option<String>}
pub struct CanvasTextFieldJson {pub content:Option<String>}
pub struct CanvasClipPathJson {pub segments:Vec<canvas2d_paint::ScenePathSegment>,pub fill_rule:Option<String>}
pub struct CanvasLayer {pub kind:String,pub id:String,pub name:String,pub data_url:Option<String>,pub role:Option<String>,pub(crate) utility:Option<String>,pub blend_mode:Option<String>,pub fill_rule:Option<String>,pub points:Option<Vec<[f64;2]>>,pub seams:Option<Vec<u8>>,pub transform:Option<Vec<f64>>,pub clip_polygons:Option<Vec<[[f64;2];4]>>,pub segments:Option<Vec<canvas2d_paint::ScenePathSegment>>,pub groups:Vec<CanvasGroup>,pub fill:Option<CanvasFillJson>,pub stroke:Option<CanvasStrokeJson>,pub image:Option<CanvasImageFieldJson>,pub text:Option<CanvasTextFieldJson>,pub clip_paths:Option<Vec<CanvasClipPathJson>>,pub gumball:Option<Value>}
'''
tests = '''
use std::alloc::{GlobalAlloc,Layout,System};use std::sync::atomic::{AtomicBool,AtomicUsize,Ordering};
struct Count;static RECORD:AtomicBool=AtomicBool::new(false);static RELEASED:AtomicUsize=AtomicUsize::new(0);
unsafe impl GlobalAlloc for Count {unsafe fn alloc(&self,l:Layout)->*mut u8{unsafe{System.alloc(l)}} unsafe fn dealloc(&self,p:*mut u8,l:Layout){if RECORD.load(Ordering::SeqCst){RELEASED.fetch_add(l.size(),Ordering::SeqCst);}unsafe{System.dealloc(p,l)}}}
#[global_allocator] static ALLOC:Count=Count;
mod retire {use super::*;
''' + implementation + '''
}
fn layer(json:Option<Value>)->CanvasLayer {CanvasLayer {kind:"rect".into(),id:"id".into(),name:"name".into(),data_url:Some("data:a".into()),role:Some("content".into()),utility:Some("utility".into()),blend_mode:Some("multiply".into()),fill_rule:Some("nonzero".into()),points:Some(vec![[1.,2.],[3.,4.]]),seams:Some(vec![1,0]),transform:Some(vec![1.,2.]),clip_polygons:Some(vec![[[0.;2];4]]),segments:Some(vec![canvas2d_paint::ScenePathSegment{kind:"line".into()}]),groups:vec![CanvasGroup{id:"g".into(),blend_mode:"normal".into(),opacity:1.}],fill:Some(CanvasFillJson{kind:Some("solid".into()),color:Some(vec![1.,2.]),stops:vec![CanvasGradientStopJson{color:Some(vec![1.])}]}),stroke:Some(CanvasStrokeJson{color:Some(vec![1.]),dash:Some(vec![1.]),cap:Some("round".into()),join:Some("round".into())}),image:Some(CanvasImageFieldJson{asset_id:Some("a".into()),src:Some("src".into())}),text:Some(CanvasTextFieldJson{content:Some("hello".into())}),clip_paths:Some(vec![CanvasClipPathJson{segments:vec![canvas2d_paint::ScenePathSegment{kind:"move".into()}],fill_rule:Some("evenodd".into())}]),gumball:json}}
#[test] fn retires_typed_tree_one_allocation_at_a_time(){
 let mut owner=retire::CanvasLayerRetirement::new(layer(Some(Value::String("meta".into()))));let mut count=0;
 while !owner.is_empty(){let demand=owner.next_demand().unwrap();let (_,refused)=owner.close_step(RetainedCloneGrant::default()).unwrap();assert_eq!(refused.copied_items,0);
 RELEASED.store(0,Ordering::SeqCst);RECORD.store(true,Ordering::SeqCst);let (_,receipt)=owner.close_step(demand).unwrap();RECORD.store(false,Ordering::SeqCst);
 assert_eq!(receipt.released_bytes,demand.maximum_release_bytes);assert_eq!(RELEASED.load(Ordering::SeqCst),receipt.released_bytes);count+=1;}
 assert!(count>40);
}
#[test] fn reports_array_extent_without_freeing_unknown_json(){
 let mut values=Vec::with_capacity(9);values.push(Value::String("nested".into()));let expected=values.capacity()*std::mem::size_of::<Value>();
 let mut owner=retire::CanvasLayerRetirement::new(layer(Some(Value::Array(values))));
 loop{match owner.next_demand(){Ok(demand)=>{owner.close_step(demand).unwrap();},Err(blocker)=>{assert_eq!(blocker,retire::CanvasLayerRetirementBlocker::JsonArray{elements:1,backing_bytes:expected});break}}}
 assert!(!owner.is_empty());std::mem::forget(owner);
}
'''
out=ticket/'🗑️generated'; source=out/'canvas-layer-retirement-test.rs'; binary=out/('canvas-layer-retirement-test.exe' if sys.platform=='win32' else 'canvas-layer-retirement-test')
source.write_text(stub+tests)
try:
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test',str(source),'-o',str(binary)],check=True)
    subprocess.run([str(binary),'--test-threads=1'],check=True)
finally:
    source.unlink(missing_ok=True);binary.unlink(missing_ok=True)
