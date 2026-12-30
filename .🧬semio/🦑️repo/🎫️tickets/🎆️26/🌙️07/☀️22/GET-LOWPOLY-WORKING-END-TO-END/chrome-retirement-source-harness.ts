import assert from "node:assert/strict";
import { mkdir, unlink } from "node:fs/promises";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine";
const surfaces = await Bun.file(`${root}/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🫧️surfaces/🖼️chrome-frame-and-main-window/🦀️.rs`).text();
const view = await Bun.file(`${root}/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🍱️view-chrome/🖼️chrome-frame-and-main-window/🦀️.rs`).text();
const dispatch = await Bun.file(`${root}/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🔁️runtime-apply/🦀️.rs`).text();
const fixture = await Bun.file(`${root}/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-input/🖥️display-and-table-transfer/retired-world-maintenance.json`).json();

function method(name: string): string {
  const start = surfaces.indexOf(`fn ${name}(`);
  assert.notEqual(start, -1, name);
  const open = surfaces.indexOf("{", start);
  let depth = 1, end = open + 1;
  while (depth && end < surfaces.length) {
    if (surfaces[end] === "{") depth++;
    if (surfaces[end] === "}") depth--;
    end++;
  }
  assert.equal(depth, 0, name);
  return surfaces.slice(start, end);
}
const constant = surfaces.match(/const WORLD3D_RETIREMENT_TERRAIN_GRANT:[^;]+;/)?.[0];
assert.ok(constant);
const routed = dispatch.slice(dispatch.indexOf("if matches!(work, FrameDeferredWork::ShellMaintenance)"));
assert.ok(routed.indexOf("world3d_retirement_pending()") < routed.indexOf("advance_world3d_retirement_step_in(cx)"));
assert.ok(routed.indexOf("advance_world3d_retirement_step_in(cx)") < routed.indexOf("#[cfg(not(target_arch = \"wasm32\"))]"));
assert.ok(view.includes("self.surfaces.chrome_maintenance_pending(&self.chrome)"));
assert.ok(!view.includes("advance_world3d_retirement_step("));

const rust = `
extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
extern crate self as infinite_world;
use std::collections::VecDeque;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct RetainedCloneGrant { maximum_items:usize, maximum_copy_bytes:usize, maximum_capacity_bytes:usize, maximum_release_bytes:usize, maximum_depth:usize }
impl RetainedCloneGrant {
 fn restricted_by(self, other:Self)->Self { Self { maximum_items:self.maximum_items.min(other.maximum_items), maximum_copy_bytes:self.maximum_copy_bytes.min(other.maximum_copy_bytes), maximum_capacity_bytes:self.maximum_capacity_bytes.min(other.maximum_capacity_bytes), maximum_release_bytes:self.maximum_release_bytes.min(other.maximum_release_bytes), maximum_depth:self.maximum_depth.min(other.maximum_depth) } }
}
pub mod retained_clone { pub use super::RetainedCloneGrant; }
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Progress { items:usize, copy:usize, capacity:usize, release:usize }
impl Progress { fn fits(self, grant:RetainedCloneGrant)->bool { self.items<=grant.maximum_items && self.copy<=grant.maximum_copy_bytes && self.capacity<=grant.maximum_capacity_bytes && self.release<=grant.maximum_release_bytes } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum ValueRefusalKind { InvariantViolated }
pub struct ValueError { progress:Progress }
impl ValueError { fn literal(_:ValueRefusalKind,_:&str)->Self{Self{progress:Progress::default()}} fn with_retained_progress(mut self,p:Progress)->Self{self.progress=p;self} }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum OriginalTurnFailure { Original, Debit(Progress), Settlement }
impl OriginalTurnFailure { fn debit_original(error:ValueError,cx:&mut StepContext<'_>)->Self {cx.failed_progress=Some(error.progress);Self::Debit(error.progress)} }
pub struct StepContext<'a> { grant:RetainedCloneGrant, yield_now:bool, posted:Progress, failed_progress:Option<Progress>, terrain_calls:usize, dynamic_calls:usize, observed:Option<RetainedCloneGrant>, _a:std::marker::PhantomData<&'a ()> }
impl StepContext<'_> {
 fn retirement_should_yield(&self)->bool{self.yield_now}
 fn retained_grant(&self)->RetainedCloneGrant{self.grant}
 fn consume_retained(&mut self,p:Progress)->Result<(),OriginalTurnFailure>{if !p.fits(self.grant){return Err(OriginalTurnFailure::Settlement)}self.posted.items+=p.items;self.posted.copy+=p.copy;self.posted.capacity+=p.capacity;self.posted.release+=p.release;Ok(())}
}
pub mod world {
 use super::*;
 #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct WorldDynamicFault(pub u8);
 #[derive(Clone,Copy)] pub enum WorldTerrainMeshPublicationStep { Idle, Pending, Complete, Fault(WorldDynamicFault) }
 pub struct Terrain { pub phase:WorldTerrainMeshPublicationStep, pub ownership:Progress }
 pub struct Scene { pub session:(), pub terrain:Terrain, pub empty:bool, pub original_error:bool }
 pub struct TerrainResult { pub step:WorldTerrainMeshPublicationStep, pub ownership:Progress }
 pub fn step_world3d_terrain_retirement(_: &mut (), terrain:&mut Terrain,grant:RetainedCloneGrant,cx:&mut StepContext<'_>)->TerrainResult {cx.terrain_calls+=1;cx.observed=Some(grant);TerrainResult{step:terrain.phase,ownership:terrain.ownership}}
}
use world::{Scene,WorldDynamicFault,WorldTerrainMeshPublicationStep as Phase};
fn world3d_dynamic_retirement_terminal_is_empty(s:&Scene)->bool{s.empty}
fn step_world3d_dynamic_retirement(s:&mut Scene,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{cx.dynamic_calls+=1;if s.original_error{return Err(OriginalTurnFailure::Original)}s.empty=true;Ok(true)}
#[derive(Default)] struct Slots { external:usize }
impl Slots { fn set_external_reservations(&mut self,n:usize)->bool{self.external=n;true} }
struct Maintenance { has_work:bool }
impl Maintenance { fn pending(&self)->bool{self.has_work} }
struct Present { maintenance:Maintenance }
struct ChromeState { chrome_present:Present }
struct SurfaceState { retired_world3d_states:VecDeque<(String,Scene)>, world3d_retirement_fault:Option<WorldDynamicFault>, world3d_states:Slots }
impl SurfaceState {
 ${constant}
 ${method("world3d_retirement_pending")}
 ${method("chrome_maintenance_pending")}
 ${method("advance_world3d_retirement_terminal")}
 ${method("advance_world3d_retirement_step_in")}
}
fn grant(items:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:8192,maximum_capacity_bytes:131072,maximum_release_bytes:32*1024*1024,maximum_depth:128}}
fn context(items:usize,yield_now:bool)->StepContext<'static>{StepContext{grant:grant(items),yield_now,posted:Progress::default(),failed_progress:None,terrain_calls:0,dynamic_calls:0,observed:None,_a:std::marker::PhantomData}}
fn surface(phase:Phase,ownership:Progress)->SurfaceState{SurfaceState{retired_world3d_states:VecDeque::from([("id".into(),Scene{session:(),terrain:world::Terrain{phase,ownership},empty:false,original_error:false})]),world3d_retirement_fault:None,world3d_states:Slots::default()}}
fn chrome(has_work:bool)->ChromeState{ChromeState{chrome_present:Present{maintenance:Maintenance{has_work}}}}

#[test]
fn denied_work_and_grant_preserve_fault_and_owner(){
 let mut s=surface(Phase::Idle,Progress::default());s.world3d_retirement_fault=Some(WorldDynamicFault(7));
 for mut cx in [context(0,false),context(1,true)] {assert_eq!(s.advance_world3d_retirement_step_in(&mut cx),Ok(true));assert_eq!(s.retired_world3d_states.len(),${fixture.deniedPending});assert_eq!(s.world3d_retirement_fault,Some(WorldDynamicFault(7)));assert_eq!((cx.terrain_calls,cx.dynamic_calls,cx.posted),(0,0,Progress::default()));}
}
#[test]
fn terrain_receipt_is_posted_once_under_the_intersected_grant(){
 let p=Progress{items:${fixture.terrainBirthItems},copy:4,capacity:8,release:16};let mut s=surface(Phase::Pending,p);let mut cx=context(4,false);
 assert_eq!(s.advance_world3d_retirement_step_in(&mut cx),Ok(true));assert_eq!(cx.posted,p);assert_eq!((cx.terrain_calls,cx.dynamic_calls),(1,0));
 assert_eq!(cx.observed.unwrap(),RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:65536,maximum_release_bytes:16*1024*1024,maximum_depth:64});
}
#[test]
fn fault_blocks_automatic_queue_but_retains_owner_and_allows_explicit_retry(){
 let mut s=surface(Phase::Fault(WorldDynamicFault(9)),Progress::default());let mut cx=context(1,false);
 assert_eq!(s.advance_world3d_retirement_step_in(&mut cx),Ok(true));assert_eq!(s.retired_world3d_states.len(),${fixture.faultOwnerRetained});assert_eq!(s.world3d_retirement_fault,Some(WorldDynamicFault(9)));
 assert_eq!(s.world3d_retirement_pending(),${fixture.faultBlockedPending});assert!(!s.chrome_maintenance_pending(&chrome(false)));assert!(s.chrome_maintenance_pending(&chrome(true)));
 let mut denied=context(0,false);assert_eq!(s.advance_world3d_retirement_step_in(&mut denied),Ok(true));assert_eq!(s.world3d_retirement_fault,Some(WorldDynamicFault(9)));
 s.retired_world3d_states.front_mut().unwrap().1.terrain.phase=Phase::Idle;let mut retry=context(1,false);
 assert_eq!(s.advance_world3d_retirement_step_in(&mut retry),Ok(false));assert_eq!(s.world3d_retirement_fault,None);assert_eq!(s.retired_world3d_states.len(),${fixture.fundedPending});assert_eq!(retry.dynamic_calls,1);
}
#[test]
fn original_failure_and_terrain_overrun_remain_distinct_and_keep_the_owner(){
 let mut s=surface(Phase::Idle,Progress::default());s.retired_world3d_states.front_mut().unwrap().1.original_error=true;let mut cx=context(1,false);
 assert_eq!(s.advance_world3d_retirement_step_in(&mut cx),Err(OriginalTurnFailure::Original));assert_eq!(s.retired_world3d_states.len(),1);
 let p=Progress{items:2,..Default::default()};let mut s=surface(Phase::Complete,p);let mut cx=context(1,false);
 assert_eq!(s.advance_world3d_retirement_step_in(&mut cx),Err(OriginalTurnFailure::Debit(p)));assert_eq!(cx.failed_progress,Some(p));assert_eq!(cx.dynamic_calls,0);assert_eq!(s.retired_world3d_states.len(),1);
}
`;
const generated = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END/🗑️generated";
await mkdir(generated, { recursive: true });
const binary = `${generated}/chrome-retirement-source-harness`;
const compiled = Bun.spawnSync(["repo", "tools", "exec", "--light", "rustup", "--", "run", "stable", "rustc", "--edition=2021", "--test", "-o", binary, "-"], { stdin: Buffer.from(rust), stdout: "inherit", stderr: "inherit", env: { ...process.env, SEMIO_HOST_CAPACITY: "off" } });
if (compiled.exitCode !== 0) process.exit(compiled.exitCode);
try { const checked = Bun.spawnSync([binary], { stdout: "inherit", stderr: "inherit" }); if (checked.exitCode !== 0) process.exitCode = checked.exitCode; }
finally { await unlink(binary).catch(() => undefined); }
