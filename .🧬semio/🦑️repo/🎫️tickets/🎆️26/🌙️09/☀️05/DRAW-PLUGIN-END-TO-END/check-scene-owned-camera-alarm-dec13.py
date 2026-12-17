"""🧪 Exercise scene-owned alarm adoption with the original native camera directory."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile
import json
import sqlite3
import subprocess
import sys

ticket=Path(__file__).resolve().parent; generated=ticket/'🗑️generated'
archive_path=generated/'wgpu-scene-owned-camera-alarm-dec13.zip'
with ZipFile(archive_path) as archive:
    manifest=json.loads(archive.read('stage.json'))
    sources={path:archive.read('tree/'+path).decode() for path in manifest['bases']}
for path,guard in manifest['bases'].items():
    value=Path(path); assert (sha256(value.read_bytes()).hexdigest() if value.exists() else None)==guard,path
driver,=[body for path,body in sources.items() if '/📷️scene-camera-dispatch/' in path]
cases=json.loads((ticket/'scene-owned-camera-wake-cases-dec13.json').read_text())
with sqlite3.connect(':memory:') as oracle:
    for case in cases:
        value=oracle.execute('''SELECT CASE WHEN :busy THEN :now+16 ELSE
          (SELECT min(due) FROM (SELECT CASE WHEN :scene<=:now THEN :now+16 ELSE :scene END AS due
          UNION ALL SELECT CASE WHEN :directory<=:now THEN :now+16 ELSE :directory END)) END''',case).fetchone()[0]
        assert value==case['wake'],case
print('Camera wake cases matched SQLite',sqlite3.sqlite_version,flush=True)
camera_path=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/⏱️camera/🦀️.rs')
camera=sources[str(camera_path)].split('\n#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]',1)[0]
def section(start,end):return driver[driver.index(start):driver.index(end)]
metadata=section('#[derive(Clone, Copy, PartialEq)]','fn camera_owns_surface')
grant=section('fn intersect_camera_grants','/// 🪙️ Receives the exact host bootstrap')
queue=section('type CameraDeadlines =','pub enum SceneCameraDispatchStep')
adopt=section('/// 📮 Attempts one slot','/// 🕒️ A Canvas2d/Paint2d `setCamera`')
adopt=adopt.replace('fn adopt_scene_camera_alarm_step(', 'pub(super) fn adopt_scene_camera_alarm_step(')
prefix=(ticket/'check-accepted-camera-dispatch-dec13.rs').read_text().split('use std::{cell::RefCell, collections::BTreeMap};',1)[0]
prefix=prefix.replace('pub mod element_contracts {','pub mod element_contracts { pub const SCENE_SURFACE_CAPACITY:usize=256;')
fixtures='''
use std::cell::RefCell;use element_contracts::ScenePointerTarget;
struct Entry {id:String,value:Camera} struct Camera {pending_canvas_camera_deadline:Option<f64>,canvas_camera_owner:Option<ScenePointerTarget>}
struct SceneMap {slots:Vec<Option<Entry>>} impl Default for SceneMap {fn default()->Self {Self{slots:(0..256).map(|_|None).collect()}}}
thread_local! { static STATES:RefCell<SceneMap>=RefCell::new(SceneMap::default()); static DEADLINES:RefCell<dispatch::CameraDeadlines>=RefCell::new(Default::default()); static RETIRING:RefCell<Option<String>>=const{RefCell::new(None)}; }
struct SceneCell<T:'static>(&'static std::thread::LocalKey<RefCell<T>>); impl<T> SceneCell<T> {fn try_with<R>(&self,f:impl FnOnce(&RefCell<T>)->R)->Option<R>{self.0.try_with(f).ok()}}
static SCENE_CAMERA_DISPATCH_DEADLINES_MS:SceneCell<dispatch::CameraDeadlines>=SceneCell(&DEADLINES);
mod canvas_frame_acceptance {use super::*;pub(super) fn try_scene_state<R>(f:impl FnOnce(&RefCell<SceneMap>)->R)->Option<R>{STATES.try_with(f).ok()}pub(super) fn with_retiring_host<R>(f:impl FnOnce(Option<&str>)->R)->Option<R>{RETIRING.try_with(|v|v.try_borrow().ok().map(|x|f(x.as_deref()))).ok().flatten()}}
const GRANT:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:8192,maximum_capacity_bytes:8192,maximum_release_bytes:8192,maximum_depth:2};
struct Directory;impl Directory{fn new()->Self{DEADLINES.with(|v|v.borrow_mut().install(GRANT).unwrap());STATES.with(|v|*v.borrow_mut()=SceneMap::default());Self}}
impl Drop for Directory{fn drop(&mut self){DEADLINES.with(|v|{let mut d=v.borrow_mut();while !d.terminal_is_empty(){d.close_step(GRANT).unwrap();}});}}
fn target(host:&str)->ScenePointerTarget {ScenePointerTarget{host_id:host.into(),window_id:"window".into(),surface_id:"surface".into(),document_id:1,window_generation:2,component_generation:3,kind:ui::SurfaceKind::Canvas2d,node:4,key:tree::NodeKey::Explicit("canvas".into())}}
fn put(index:usize,host:&str,at:f64){STATES.with(|v|v.borrow_mut().slots[index]=Some(Entry{id:host.into(),value:Camera{pending_canvas_camera_deadline:Some(at),canvas_camera_owner:Some(target(host))}}));}
fn pending(index:usize)->Option<f64>{STATES.with(|v|v.borrow().slots[index].as_ref().unwrap().value.pending_canvas_camera_deadline)}
'''
module=(metadata+grant+queue+'\n#[derive(Debug,PartialEq)] pub enum SceneCameraDispatchStep {Pending,Complete}\npub struct SceneCameraDispatchCursor {pub adoption_scan:usize}\n'+adopt).replace('type CameraDeadlines =','pub(super) type CameraDeadlines =').replace('fn queue_scene_camera_deadline(', 'pub(super) fn queue_scene_camera_deadline(')
tests='''
#[test] fn busy_slot_is_preserved_and_next_slot_can_progress(){
 let _owner=Directory::new();put(0,"a",100.);put(1,"b",200.);let mut cursor=dispatch::SceneCameraDispatchCursor{adoption_scan:0};
 DEADLINES.with(|v|{let _held=v.borrow_mut();let (step,_)=cursor.adopt_scene_camera_alarm_step(GRANT);assert_eq!(step,dispatch::SceneCameraDispatchStep::Pending);});
 assert_eq!(pending(0),Some(100.));let (_,progress)=cursor.adopt_scene_camera_alarm_step(GRANT);assert_eq!(progress.copied_items,1);assert!(progress.copied_bytes<=GRANT.maximum_copy_bytes);assert_eq!(pending(1),None);
 let mut retry=dispatch::SceneCameraDispatchCursor{adoption_scan:0};retry.adopt_scene_camera_alarm_step(GRANT);assert_eq!(pending(0),None);
 DEADLINES.with(|v|{let d=v.borrow();assert_eq!(d.get("a").unwrap().at_ms,100.);assert_eq!(d.get("b").unwrap().at_ms,200.);});
}
#[test] fn full_directory_refusal_preserves_deadline_for_later(){
 let _owner=Directory::new();DEADLINES.with(|v|{let mut d=v.borrow_mut();for i in 0..256 {let owner=target(&format!("h{i}"));dispatch::queue_scene_camera_deadline(&mut d,&owner,&owner.host_id,&owner.surface_id,1000.,GRANT).unwrap();}});
 put(0,"blocked",120.);let mut cursor=dispatch::SceneCameraDispatchCursor{adoption_scan:0};cursor.adopt_scene_camera_alarm_step(GRANT);assert_eq!(pending(0),Some(120.));
 DEADLINES.with(|v|{let mut d=v.borrow_mut();d.close_step(GRANT).unwrap();d.close_step(GRANT).unwrap();});
 let mut retry=dispatch::SceneCameraDispatchCursor{adoption_scan:0};retry.adopt_scene_camera_alarm_step(GRANT);assert_eq!(pending(0),None);DEADLINES.with(|v|assert_eq!(v.borrow().get("blocked").unwrap().at_ms,120.));
}
#[test] fn newer_directory_deadline_wins_and_removal_cannot_retarget(){
 let _owner=Directory::new();let a=target("a");DEADLINES.with(|v|dispatch::queue_scene_camera_deadline(&mut v.borrow_mut(),&a,&a.host_id,&a.surface_id,300.,GRANT).unwrap());
 put(0,"a",120.);let mut cursor=dispatch::SceneCameraDispatchCursor{adoption_scan:0};cursor.adopt_scene_camera_alarm_step(GRANT);assert_eq!(pending(0),None);DEADLINES.with(|v|assert_eq!(v.borrow().get("a").unwrap().at_ms,300.));
 put(1,"gone",100.);STATES.with(|v|v.borrow_mut().slots[1]=None);cursor.adopt_scene_camera_alarm_step(GRANT);DEADLINES.with(|v|assert!(v.borrow().get("gone").is_none()));
}
#[test] fn underfunded_scan_does_not_advance_and_all_fixed_slots_are_bounded(){
 let _owner=Directory::new();put(255,"last",77.);let mut cursor=dispatch::SceneCameraDispatchCursor{adoption_scan:0};cursor.adopt_scene_camera_alarm_step(Default::default());assert_eq!(cursor.adoption_scan,0);
 assert_eq!(cursor.adopt_scene_camera_alarm_step(GRANT).0,dispatch::SceneCameraDispatchStep::Pending);assert_eq!(cursor.adoption_scan,256);assert_eq!(pending(255),None);assert_eq!(cursor.adopt_scene_camera_alarm_step(GRANT).0,dispatch::SceneCameraDispatchStep::Complete);
}
#[test] fn no_alarms_finish_in_one_bounded_search(){
 let _owner=Directory::new();let mut cursor=dispatch::SceneCameraDispatchCursor{adoption_scan:0};let mut shallow=GRANT;shallow.maximum_depth=1;let (step,progress)=cursor.adopt_scene_camera_alarm_step(shallow);assert_eq!(step,dispatch::SceneCameraDispatchStep::Complete);assert_eq!(progress.copied_items,1);
}
#[test] fn busy_scene_finishes_pass_and_wake_keeps_retry_alive(){
 let _owner=Directory::new();put(0,"a",100.);let mut cursor=dispatch::SceneCameraDispatchCursor{adoption_scan:0};
 STATES.with(|v|{let _held=v.borrow_mut();assert_eq!(cursor.adopt_scene_camera_alarm_step(GRANT).0,dispatch::SceneCameraDispatchStep::Complete);assert_eq!(dispatch::next_canvas_camera_wake_ms(90.),Some(106.));});
 assert_eq!(pending(0),Some(100.));assert_eq!(dispatch::next_canvas_camera_wake_ms(90.),Some(100.));
 let mut retry=dispatch::SceneCameraDispatchCursor{adoption_scan:0};retry.adopt_scene_camera_alarm_step(GRANT);assert_eq!(pending(0),None);
}
#[test] fn wake_covers_pending_due_directory_and_busy_borrows(){
 let _owner=Directory::new();assert_eq!(dispatch::next_canvas_camera_wake_ms(0.),None);
 put(0,"a",120.);put(1,"b",80.);assert_eq!(dispatch::next_canvas_camera_wake_ms(0.),Some(80.));assert_eq!(dispatch::next_canvas_camera_wake_ms(90.),Some(106.));
 STATES.with(|v|{let _held=v.borrow_mut();assert_eq!(dispatch::next_canvas_camera_wake_ms(1.),Some(17.));});
 STATES.with(|v|*v.borrow_mut()=SceneMap::default());let owner=target("a");
 DEADLINES.with(|v|dispatch::queue_scene_camera_deadline(&mut v.borrow_mut(),&owner,&owner.host_id,&owner.surface_id,75.,GRANT).unwrap());
 assert_eq!(dispatch::next_canvas_camera_wake_ms(1.),Some(75.));assert_eq!(dispatch::next_canvas_camera_wake_ms(80.),Some(96.));
 DEADLINES.with(|v|{let _held=v.borrow_mut();assert_eq!(dispatch::next_canvas_camera_wake_ms(1.),Some(17.));});
}
'''
source=prefix+fixtures+'\nmod camera_storage {\n'+camera+'\n}\nmod dispatch {use super::*;\n'+module+'\n}\n'+tests
rust=['repo','tools','exec','--light','rustc','--','--edition=2024']
parsed='\n'.join('mod stage_'+str(i)+' {\n'+value+'\n}' for i,value in enumerate(sources.values()))
subprocess.run(rust+['-Zparse-crate-root-only','-'],input=parsed,text=True,check=True)
binary=generated/('scene-owned-alarm-test.exe' if sys.platform=='win32' else 'scene-owned-alarm-test')
try:
    subprocess.run(rust+['--test','-A','dead_code','-','-o',str(binary)],input=source,text=True,check=True)
    subprocess.run([str(binary.resolve()),'--test-threads=1'],check=True)
finally:binary.unlink(missing_ok=True)
print('Native exact camera directory + adoption harness',sha256(source.encode()).hexdigest())
