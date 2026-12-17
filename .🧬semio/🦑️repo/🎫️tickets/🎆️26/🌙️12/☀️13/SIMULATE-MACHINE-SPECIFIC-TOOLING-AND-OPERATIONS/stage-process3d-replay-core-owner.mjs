import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {dirname,relative,resolve} from "node:path";
const project="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/",inf=project+"🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/",unit=project+"🔨️modules/🌳️replay-core/",prefix=globalThis.tenonerCenteredPrefix,out=[];
const get=p=>prefix?.get(p)??readFile(p,"utf8");
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
const edits=new Map();async function edit(p,f){let s=edits.get(p)?.[1]??await get(p);let before=edits.get(p)?.[0]??s;edits.set(p,[before,f(s)])}
function add(p,s){assert(!prefix?.has(p));out.push([p,null,s])}
function extractFunction(s,needle){const i=s.indexOf(needle);assert(i>=0,needle);let open=s.indexOf("{",i),depth=0,quote=false,escape=false;for(let j=open;j<s.length;j++){let c=s[j];if(quote){if(escape)escape=false;else if(c==="\\")escape=true;else if(c==='"')quote=false;continue}if(c==='"'){quote=true;continue}if(c==="{")depth++;else if(c==="}"&&--depth===0)return [s.slice(i,j+1),s.slice(0,i)+s.slice(j+1)];}throw Error("unclosed "+needle)}
const rootPath=inf+"🦀️.rs",evalPath=inf+"🌳tree/🧮️evaluation/🦀️.rs",treePath=inf+"🌳tree/🦀️.rs",twist=inf+"🌀️twist-drill-planning/🦀️.rs",placementPath=inf+"🌳tree/📍️placement/🦀️.rs";
let source=await get(rootPath),evaluation=await get(evalPath);
const start=evaluation.indexOf("pub fn palletizer_placement_at("),end=evaluation.indexOf("//#region 🔖️Preview",start);assert(start>0&&end>start);
let placement=evaluation.slice(start,end),core=evaluation.slice(0,start)+evaluation.slice(end),shared="";
for(const name of ["resolve_rivet_pair","certified_wood_screw_drive","move_member_bounds_at"]){let fn,needle=(name==="move_member_bounds_at"?"pub fn ":"fn ")+name;[fn,placement]=extractFunction(placement,needle);if(name==="move_member_bounds_at")fn="/// 🛷️ Resolves a live selected member and the bounded move it can make without contact interference.\n"+fn;shared+=fn.replace(/^fn /,"pub fn ")+"\n";}
placement=once(placement,"/// 🛷️ Resolves a live selected member and the bounded move it can make without contact interference.\n","");
placement=once(placement,"pub fn wood_screw_gun_placement_at(","/// 🎯️ Snaps a nearby pick to the certified pilot axis and validates the selected member and virtual supports.\npub fn wood_screw_gun_placement_at(");
core=once(core,"//#region 🔖️Preview",shared+"\n//#region 🔖️Preview");
const names=[...core.matchAll(/^fn ([a-z_]+)\s*(?:<[^\n]*?>)?\s*\(/gm)].map(x=>x[1]).filter(n=>new RegExp("\\b"+n+"\\s*(?:::<[^>]+>)?\\s*\\(").test(placement));
for(const n of names)core=once(core,"fn "+n+"(", "pub fn "+n+"(");
core=core.replaceAll("pub(crate) fn combine(","pub fn combine(").replaceAll("pub(crate) fn output_signature(","pub fn output_signature(");
core=once(core,"struct BlindPilotWitness {","pub struct BlindPilotWitness {");
core=once(core,"/// 🧱️ One solid of the evaluation",`impl BlindPilotWitness {
 pub fn stock(&self)->[[f64;3];2]{self.stock}
 pub fn center(&self)->[f64;2]{self.center}
 pub fn radius(&self)->f64{self.radius}
 pub fn depth(&self)->f64{self.depth}
 pub fn tip_depth(&self)->f64{self.tip_depth}
}
/// 🧱️ One solid of the evaluation`);
core=once(core,"type WeldMember<'a> =", "pub type WeldMember<'a> =");
core=once(core,"    fn certified_bounds(&self, material: StockMaterial)",`    pub fn bounds(&self)->[[f64;3];2]{self.bounds}
    pub fn certified_stock(&self)->Option<(StockMaterial,[[f64;3];2])>{self.certified_stock}
    pub fn bore(&self)->Option<&semio_framework_3d_brep_engine::OpenBoreCertificate>{self.bore.as_ref()}
    pub fn blind_pilot(&self)->Option<BlindPilotWitness>{self.blind_pilot}
    pub fn member_identity(&self)->Option<&Arc<str>>{self.member_id.as_ref()}
    pub fn certified_bounds(&self, material: StockMaterial)`);
core=once(core,"impl ProcessPreviewReplay {",`impl ProcessPreviewReplay {
    pub fn replay_at(&mut self,scene:&ProcessWorkingScene,cursor:Option<usize>)->Result<ProcessTreeReplay,BrepError>{replay_tree(&mut self.replay,scene,cursor)}
    pub fn retire_unreferenced(&mut self){self.replay.retire_unreferenced();}
`);
core=once(core,"    fn certified_stock_bounds(", "    pub fn certified_stock_bounds(");
placement=placement.replace(/replay_tree\(\s*&mut preview\.replay\s*,/g,"preview.replay_at(").replace(/preview\.replay\.retire_unreferenced\(\)/g,"preview.retire_unreferenced()");
placement=placement.replace(/\.certified_stock\b(?!\s*\()/g,".certified_stock()").replace(/\.bounds\b(?!\s*\()/g,".bounds()");
placement=placement.replaceAll("piece.member_id.as_ref()","piece.member_identity()").replace(/piece\.material\b(?!\s*\()/g,"piece.declared_material()").replaceAll("piece.bore.as_ref()","piece.bore()").replace(/piece\.bore\b(?!\s*\()/g,"piece.bore()").replace(/piece\.blind_pilot\b(?!\s*\()/g,"piece.blind_pilot()");
for(const field of ["stock","center","radius","depth","tip_depth"])placement=placement.replace(new RegExp("pilot\\."+field+"\\b(?!\\s*\\()","g"),"pilot."+field+"()");
assert(!/preview\.replay\b/.test(placement));
const header=evaluation.slice(0,evaluation.indexOf("//#region 🔖️Memo")).replace("use super::*;","use crate::*;\nuse super::*;").replace('#[path = "../🪛️pocket-jig-boundary/🦀️.rs"]\nmod pocket_jig_boundary;',"");
add(placementPath,header+placement);
await edit(evalPath,()=>core);
await edit(treePath,s=>once(s,"pub use super::super::bounds::BoundingBox;","pub use crate::bounds::BoundingBox;"));
const helpersStart=source.indexOf("//#region 🔖️KernelReplay"),helpersEnd=source.indexOf("//#region 🔖️CapabilityValidation",helpersStart);assert(helpersStart>=0&&helpersEnd>helpersStart);
let geometry=source.slice(helpersStart,helpersEnd);
source=source.slice(0,helpersStart)+"pub use process3d_replay_core::{primitive_centre_offset,validate_routed_pass,routed_pass_wire_segments};\n\n"+source.slice(helpersEnd);
const hashStart=source.indexOf("/// 🧮️ Hashes typed semantic values"),hashEnd=source.indexOf("#[cfg(test)]",hashStart);assert(hashStart>0&&hashEnd>hashStart);
const hash=source.slice(hashStart,hashEnd);source=source.slice(0,hashStart)+"pub use process3d_replay_core::hash_value;\n\n"+source.slice(hashEnd);
source=once(source,'#[path = "🌀️twist-drill-planning/🦀️.rs"]\npub mod twist_drill;','pub use process3d_replay_core::twist_drill;');
const treeBlock='#[path = "."]\npub mod tree {\n    #[path = "🌳tree/🦀️.rs"]\n    mod component;\n    pub use component::*;\n}';
source=once(source,treeBlock,"pub use process3d_replay_core::tree;");
source=once(source,'#[path = "🌳tree/🧮️evaluation/🦀️.rs"]\nmod evaluation;',`#[path = "."]
mod evaluation {
 pub use process3d_replay_core::*;
 #[path = "🌳tree/📍️placement/🦀️.rs"]
 mod placement;
 pub use placement::*;
}`);
const prefixTests='#[cfg(test)]\n#[path = "🧪️tests/📦️prefix-memo/🦀️.rs"]\nmod prefix_memo_tests;';source=once(source,prefixTests,"");
await edit(rootPath,()=>source);
const rel=p=>relative(dirname(unit+"🦀️.rs"),p).split("\\").join("/");
const original=await get(rootPath),modules=original.slice(original.indexOf("pub use semio_s_artifact_process_process3d_machine_planning::curing;"),original.indexOf("pub use process3d_capability_rules::bounds;")).replace('#[path = "🌀️twist-drill-planning/🦀️.rs"]\npub mod twist_drill;', '#[path = "'+rel(twist)+'"]\npub mod twist_drill;');
const shell=`//! 🌳️ Replay core for Process3D certified physical histories.
${modules}
pub use semio_s_artifact_process_process3d_machine_planning::pocket_jig;
pub use process3d_capability_rules::{bounds,ValidationContext};
pub use bounds::BoundingBox;
use semio_s_artifact_process_process3d_model::snapshot::{Capability, MeasureRecipe, Pose, Process3dSnapshot, ProcessMeasure, ProcessWorkingScene, Stock, WorkingSolid};
use semio_framework_value::{FromValue,ToValue};
use semio_framework_3d_brep_engine::{Brep,BrepError,BrepKernel,GeometryHandle};
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap,HashSet,VecDeque};
use std::hash::{Hash,Hasher};
const PROCESS3D_TESSELLATION_TOLERANCE:f64=0.05;
const PROCESS3D_KERNEL_MEMO_CAP:usize=128;
#[path = "${rel(treePath)}"]
pub mod tree;
#[path = "${rel(evalPath)}"]
mod evaluation;
pub use evaluation::*;
${geometry}
${hash}
#[cfg(test)]
#[path = "${rel(inf+"🧪️tests/📦️prefix-memo/🦀️.rs")}"]
mod prefix_memo_tests;
`;
add(unit+"🦀️.rs",shell);
const manifest=unit+"📦️packages/🦀️rust/Cargo.toml",workspace=relative(dirname(manifest),project).split("\\").join("/");
const cargo=`[package]
workspace = "${workspace}"
name = "semio-s-artifact-process-process3d-replay-core"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "Process3D certified replay core"
[package.metadata.semio]
role = "library"
[lints]
workspace = true
[lib]
name = "process3d_replay_core"
path = "../../🦀️.rs"
[dependencies]
process3d-capability-rules = { workspace = true }
semio-s-artifact-process-process3d-machine-planning = { workspace = true }
semio-framework-3d-brep-engine = { workspace = true }
semio-framework-value = { workspace = true }
semio-framework-value-derive = { workspace = true }
semio-plugin = { workspace = true }
semio-s-artifact-process-process3d-model = { workspace = true }
[dev-dependencies]
serde_json = { workspace = true }
`;Bun.TOML.parse(cargo);add(manifest,cargo);
await edit(inf+"📦️packages/🦀️rust/Cargo.toml",s=>once(s,"[dependencies]\n","[dependencies]\nprocess3d-replay-core = { workspace = true }\n"));
await edit(project+"Cargo.toml",s=>{let member='    "🔨️modules/🪚️cut-planning/📦️packages/🦀️rust",';s=once(s,member,member+'\n    "🔨️modules/🌳️replay-core/📦️packages/🦀️rust",');let anchor="[workspace.dependencies.process3d-capability-rules]";s=once(s,anchor,'[workspace.dependencies.process3d-replay-core]\npackage = "semio-s-artifact-process-process3d-replay-core"\npath = "🔨️modules/🌳️replay-core/📦️packages/🦀️rust"\n\n'+anchor);Bun.TOML.parse(s);return s});
const packageName="semio-s-artifact-process-process3d-replay-core",deps=["process3d-capability-rules","semio-framework-3d-brep-engine","semio-framework-value","semio-framework-value-derive","semio-plugin","semio-s-artifact-process-process3d-machine-planning","semio-s-artifact-process-process3d-model","serde_json"];
for(const path of [project+"Cargo.lock","🌎️hub/Cargo.lock"])await edit(path,s=>{assert(!s.includes('name = "'+packageName+'"'));let mark='[[package]]\nname = "semio-s-artifact-process-process3d-inferences"',i=s.indexOf(mark),end=s.indexOf("\n[[package]]",i+1);assert(i>=0&&end>i);let b=s.slice(i,end);b=once(b,"dependencies = [\n","dependencies = [\n \""+packageName+"\",\n");s=s.slice(0,i)+b+s.slice(end);let rows=[...s.matchAll(/\[\[package\]\]\nname = "([^"]+)"/g)],next=rows.find(x=>x[1]>packageName);assert(next);let entry='[[package]]\nname = "'+packageName+'"\nversion = "0.1.0"\ndependencies = [\n'+deps.map(x=>' "'+x+'",\n').join("")+']\n\n';s=s.slice(0,next.index)+entry+s.slice(next.index);Bun.TOML.parse(s);return s});
for(const [p,[before,after]] of edits)out.push([p,before,after]);
for(const [p,,value] of out){assert(Buffer.byteLength(resolve(p))<=256,p);if(!p.endsWith(".rs"))continue;let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString())}
console.log("Replay core and selected-piece placement ownership staged; type check required. Shared internal helpers: "+names.join(", "));
export const plannedEdits=out;
