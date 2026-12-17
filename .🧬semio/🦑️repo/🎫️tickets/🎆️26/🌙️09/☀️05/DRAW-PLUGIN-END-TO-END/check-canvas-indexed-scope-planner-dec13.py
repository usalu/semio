"""🧪 Compare indexed planning with the exact staged planner and neutral cases."""
from pathlib import Path
from zipfile import ZipFile
import json
import sqlite3
import subprocess
import sys

ticket=Path(__file__).resolve().parent;out=ticket/'🗑️generated'
cases=json.loads((ticket/'wgpu-group-scopes-cases-dec13.json').read_text())['cases']
with sqlite3.connect(':memory:') as oracle:
    for case in (case for case in cases if 'expected' in case):
        rows=oracle.execute('''select cast(key as integer),value,json_extract(value,'$.role'),json_extract(value,'$.visible'),
            coalesce(json_extract(value,'$.opacity'),1),coalesce(json_extract(value,'$.blendMode'),'normal') from json_each(?)''',
            (json.dumps(case['layers']),)).fetchall()
        opened=[]; actual=[]
        for index,raw,role,visible,opacity,blend in rows:
            if role=='meta' or visible==0:continue
            groups=oracle.execute('''select json_extract(value,'$.id'),json_extract(value,'$.opacity'),json_extract(value,'$.blendMode') from json_each(?,'$.groups') order by cast(key as integer)''',(raw,)).fetchall()
            common=0
            while common<min(len(opened),len(groups)) and opened[common][0]==groups[common][0]:common+=1
            actual.extend('-g:'+g[0] for g in reversed(opened[common:]))
            actual.extend(f'+g:{g[0]}:{g[1]:g}:{g[2]}' for g in groups[common:])
            isolated=opacity!=1 or blend!='normal'
            if isolated:actual.append(f'+l:{index}:{opacity:g}:{blend}')
            actual.append(f'p:{index}')
            if isolated:actual.append(f'-l:{index}')
            opened=groups
        actual.extend('-g:'+g[0] for g in reversed(opened))
        assert actual==case['expected'],case['name']
print('Independent SQLite/Python scope oracle matched',sqlite3.sqlite_version,flush=True)
with ZipFile(out/'wgpu-group-scopes-dec13.zip') as archive:
    name,=[name for name in archive.namelist() if name.endswith('editor-ink-gumball-and-canvas-layer-wire/🦀️.rs')]
    wire=archive.read(name).decode().split('//#region 🖌️CanvasLayerWire\n')[1]
host=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🦀️.rs').read_text()
marker='#[derive(Clone, Debug, Default, Deserialize, PartialEq)]\n#[serde(rename_all = "camelCase")]\npub struct ScenePathSegment'
segment=marker+host.split(marker,1)[1].split('\n}',1)[0]+'\n}'
face=Path('🧰️framework/🔨️modules/🖱️ui/🔤️typography/🧩️component/🔠️text-faces-and-kerning/🦀️.rs').read_text()
marker='#[derive(Clone, Copy, Debug, Default, Hash, PartialEq, Eq, serde::Serialize, serde::Deserialize)]\npub enum TextFace'
face=marker+face.split(marker,1)[1].split('\n}',1)[0]+'\n}'
stub='''
extern crate self as semio_framework_job;extern crate self as semio_renderer_wgpu_scene_state;
#[derive(Clone,Copy,Default)] pub struct RetainedCloneGrant {pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize,pub maximum_depth:usize}
#[derive(Default)] pub struct RetainedCloneProgress {pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}
'''
tests='''
use std::alloc::{GlobalAlloc,Layout,System};use std::sync::atomic::{AtomicBool,AtomicUsize,Ordering};
struct Count;static RECORD:AtomicBool=AtomicBool::new(false);static ALLOCATED:AtomicUsize=AtomicUsize::new(0);static RELEASED:AtomicUsize=AtomicUsize::new(0);
unsafe impl GlobalAlloc for Count {unsafe fn alloc(&self,l:Layout)->*mut u8{if RECORD.load(Ordering::SeqCst){ALLOCATED.fetch_add(l.size(),Ordering::SeqCst);}unsafe{System.alloc(l)}} unsafe fn dealloc(&self,p:*mut u8,l:Layout){if RECORD.load(Ordering::SeqCst){RELEASED.fetch_add(l.size(),Ordering::SeqCst);}unsafe{System.dealloc(p,l)}}}
#[global_allocator] static ALLOC:Count=Count;
#[path="../canvas-indexed-scope-planner-dec13.rs"] mod indexed;
use indexed::{CanvasIndexedScopePlanner,CanvasIndexedPlanStep,CanvasIndexedPlanError,CanvasCompactScopeOp as Op};
const GRANT:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:65536,maximum_capacity_bytes:16777216,maximum_release_bytes:16777216,maximum_depth:4};
fn label(id:&CanvasScopeIdentity)->String {match id{CanvasScopeIdentity::Group(id)=>format!("g:{id}"),CanvasScopeIdentity::Layer(i)=>format!("l:{i}")}}
fn legacy(ops:&[CanvasScopeOp])->Vec<String>{ops.iter().map(|op|match op{CanvasScopeOp::Begin(s)=>format!("+{}:{}:{}",label(&s.identity),s.opacity,s.blend_mode),CanvasScopeOp::Paint(i)=>format!("p:{i}"),CanvasScopeOp::End(id)=>format!("-{}",label(id))}).collect()}
fn indexed_label(op:Op,layers:&[CanvasLayer])->String{match op{
 Op::BeginGroup(r)=>{let g=&layers[r.layer].groups[r.depth];format!("+g:{}:{}:{}",g.id,g.opacity,g.blend_mode)},
 Op::EndGroup(r)=>format!("-g:{}",layers[r.layer].groups[r.depth].id),
 Op::BeginLayer(i)=>format!("+l:{i}:{}:{}",layers[i].opacity.unwrap_or(1.),layers[i].blend_mode.as_deref().unwrap_or("normal")),
 Op::Paint(i)=>format!("p:{i}"),Op::EndLayer(i)=>format!("-l:{i}")}}
fn finish(mut owner:CanvasIndexedScopePlanner)->(Result<Vec<String>,String>,usize){
 let mut output=Vec::new();let mut steps=0;let mut denied=false;let original=owner.input().unwrap().as_ptr();
 let result=loop{
  let demand=owner.next_demand().unwrap();
  if demand.maximum_capacity_bytes>0&&!denied{let mut low=GRANT;low.maximum_capacity_bytes=0;assert!(matches!(owner.step(low).0,CanvasIndexedPlanStep::Pending));assert_eq!(owner.next_demand().unwrap().maximum_capacity_bytes,demand.maximum_capacity_bytes);denied=true;}
  ALLOCATED.store(0,Ordering::SeqCst);RECORD.store(true,Ordering::SeqCst);let (step,progress)=owner.step(GRANT);RECORD.store(false,Ordering::SeqCst);
  assert_eq!(ALLOCATED.load(Ordering::SeqCst),progress.retained_capacity_bytes);assert!(progress.copied_bytes<=GRANT.maximum_copy_bytes);steps+=1;assert!(steps<1000000);
  match step {CanvasIndexedPlanStep::Pending=>{},CanvasIndexedPlanStep::Operation(op)=>output.push(indexed_label(op,owner.input().unwrap())),CanvasIndexedPlanStep::Complete=>break Ok(output),CanvasIndexedPlanStep::Rejected(error)=>{assert!(output.is_empty());break Err(match error{CanvasIndexedPlanError::Scope(e)=>format!("{e:?}"),other=>format!("{other:?}")});},CanvasIndexedPlanStep::Cancelled=>panic!("unexpected cancellation")}
 };
 let demand=owner.next_close_demand().unwrap();if demand.maximum_release_bytes>0 {let mut low=GRANT;low.maximum_release_bytes=0;assert!(!owner.close_index_step(low).unwrap().0);}
 RELEASED.store(0,Ordering::SeqCst);RECORD.store(true,Ordering::SeqCst);let (done,progress)=owner.close_index_step(GRANT).unwrap();RECORD.store(false,Ordering::SeqCst);
 assert!(done);assert_eq!(RELEASED.load(Ordering::SeqCst),progress.released_bytes);
 let (layers,_)=owner.take_input(GRANT).unwrap();assert_eq!(layers.as_ptr(),original);drop(layers);(result,steps)
}
#[test] fn matches_language_neutral_cases_and_previous_planner(){
 let input:serde_json::Value=serde_json::from_slice(&std::fs::read(std::env::var("CANVAS_SCOPE_CASES").unwrap()).unwrap()).unwrap();
 for case in input["cases"].as_array().unwrap(){let layers=serde_json::from_value::<Vec<CanvasLayer>>(case["layers"].clone());
  if case["error"]=="Wire"{assert!(layers.is_err());continue}let layers=layers.unwrap();let depth=case["maxDepth"].as_u64().unwrap_or(4) as usize;
  let reference=canvas_scope_plan(&layers,depth).map(|ops|legacy(&ops)).map_err(|error|format!("{error:?}"));let (actual,_)=finish(CanvasIndexedScopePlanner::new(layers,depth));
  assert_eq!(actual,reference,"{}",case["name"]);if case["error"].is_string(){assert_eq!(actual.unwrap_err(),case["error"].as_str().unwrap());}else{assert_eq!(serde_json::to_value(actual.unwrap()).unwrap(),case["expected"]);}
 }
}
#[test] fn long_ids_are_incremental_and_cancellation_returns_original_owner(){
 let long="x".repeat(4097);let json=serde_json::json!([{"groups":[{"id":long,"opacity":1.,"blendMode":"normal"}]},{"groups":[{"id":long,"opacity":1.,"blendMode":"normal"}]}]);
 let layers:Vec<CanvasLayer>=serde_json::from_value(json).unwrap();let (_,steps)=finish(CanvasIndexedScopePlanner::new(layers,4));assert!(steps>150);
 let layers:Vec<CanvasLayer>=serde_json::from_str(r#"[{"groups":[{"id":"g","opacity":1,"blendMode":"normal"}]}]"#).unwrap();let ptr=layers.as_ptr();let mut owner=CanvasIndexedScopePlanner::new(layers,4);
 for _ in 0..3{owner.step(GRANT);}owner.cancel();assert!(matches!(owner.step(GRANT).0,CanvasIndexedPlanStep::Cancelled));assert!(owner.close_index_step(GRANT).unwrap().0);let (layers,_)=owner.take_input(GRANT).unwrap();assert_eq!(ptr,layers.as_ptr());drop(layers);
}
#[test] fn many_distinct_groups_do_not_trigger_quadratic_steps(){
 let values:Vec<_>=(0..2000).map(|i|serde_json::json!({"groups":[{"id":format!("group-{i}"),"opacity":1,"blendMode":"normal"}]})).collect();
 let layers:Vec<CanvasLayer>=serde_json::from_value(serde_json::Value::Array(values)).unwrap();let (result,steps)=finish(CanvasIndexedScopePlanner::new(layers,4));assert!(result.is_ok());assert!(steps<2000*40,"steps={steps}");
}
#[test] fn excessive_hash_collisions_are_refused_with_original_input_retained(){
 fn hash(value:&str)->u64{value.bytes().fold(0xcbf29ce484222325u64,|h,b|(h^u64::from(b)).wrapping_mul(0x100000001b3))}
 let mut names=Vec::new();for i in 0..100000{let name=format!("collision-{i}");if hash(&name)&127==0{names.push(name);if names.len()==33{break}}}assert_eq!(names.len(),33);
 let values:Vec<_>=names.into_iter().map(|name|serde_json::json!({"groups":[{"id":name,"opacity":1,"blendMode":"normal"}]})).collect();
 let layers:Vec<CanvasLayer>=serde_json::from_value(serde_json::Value::Array(values)).unwrap();assert!(canvas_scope_plan(&layers,4).is_ok());let (result,_)=finish(CanvasIndexedScopePlanner::new(layers,4));assert_eq!(result.unwrap_err(),"ProbeLimit");
}
'''
body='\n'.join([stub,'use serde::Deserialize;','mod canvas2d_paint { use serde::Deserialize;',segment,'}',face,wire,tests])
cached=out/'vfr4';base=Path('.cache/b/r/m/u/l/p43afb/debug/build');serde_json,=(base/'serde_json/f02f1cc8e28e2438/out').glob('*.rlib');serde,=(base/'serde/a902e48b691d4d54/out').glob('*.rlib')
source=out/'canvas-indexed-scope-test.rs';binary=out/('canvas-indexed-scope-test.exe' if sys.platform=='win32' else 'canvas-indexed-scope-test');rsp=out/'canvas-indexed-scope-test.rsp';source.write_text(body)
args=['--edition=2024','--test','-L',f'dependency={cached}',str(source),'-o',str(binary),'--extern',f'serde_json={serde_json.with_suffix(".rmeta")}','--extern',f'serde={serde.with_suffix(".rmeta")}','--extern',f'serde_json={serde_json}','--extern',f'serde={serde}']
previous=(cached/'semio_s_artifact_draw_drawing_scene_mounted-exact.rsp').read_text().splitlines()
for a,b in zip(previous,previous[1:]):
    if a=='-L':args.extend((a,b))
rsp.write_text('\n'.join(args)+'\n')
try:
    subprocess.run(['repo','tools','exec','--light','rustc','--','@'+str(rsp)],check=True)
    import os
    env=os.environ.copy();env['CANVAS_SCOPE_CASES']=str(ticket/'wgpu-group-scopes-cases-dec13.json')
    subprocess.run([str(binary),'--test-threads=1'],env=env,check=True)
finally:source.unlink(missing_ok=True);binary.unlink(missing_ok=True);rsp.unlink(missing_ok=True)
