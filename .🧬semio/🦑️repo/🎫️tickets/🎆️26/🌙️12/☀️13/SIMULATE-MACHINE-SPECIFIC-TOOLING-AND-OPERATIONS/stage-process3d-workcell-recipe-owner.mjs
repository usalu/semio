import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";

const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences";
const evaluation=root+"/🌳tree/🧮️evaluation/🦀️.rs";
const planning=root+"/🛠️machine-planning";
const owner=planning+"/🪚️recipe-adapters/🦀️.rs";
const target=planning+"/🪚️recipe-adapters/🔍️workcell/🦀️.rs";
const prefix=globalThis.process3dWorkcellRecipePrefix;
const base=path=>prefix?.get(path)??readFile(path,"utf8");
const once=(value,anchor,replacement)=>{
    assert.equal(value.split(anchor).length,2,anchor);
    return value.replace(anchor,()=>replacement);
};
function range(value,start,end) {
    const a=value.indexOf(start),b=value.indexOf(end,a);
    assert(a>=0&&b>a);
    return value.slice(a,b);
}
const before=await base(evaluation);
const early=range(before,"/// 🧱️ Checks the material and minimum gauge","/// 🪵️ Modeled top-face coverage");
const later=range(before,"fn member_bounds(","fn movable_member(");
const moved=early+later;
const names=[
    "certified_through_profile","certified_annular_drill","certified_band_saw","certified_air_bend","certified_shear",
    "vibration_progress","member_bounds","certified_wall_saw_panel","certified_palletizer",
];
for(const name of names) assert.equal(moved.split("\nfn "+name+"(").length,2,name);
const imports=`//! 🧰️ Resolves persisted workshop operations against their calibrated machine plans.
use semio_framework_3d_brep_engine::BrepError;
use semio_s_artifact_process_process3d_records::document_records::{ProcessMeasure, ProfileProcess, StockMaterial};
use crate::annular_drilling::{resolve_annular_drill, AnnularDrillPlan, AnnularDrillSettings};
use crate::assembly_members::member_placement_bounds;
use crate::band_saw::{resolve_band_saw, BandSawPlan, BandSawSettings};
use crate::press_brake::{resolve_air_bend, AirBendPlan, AirBendSettings};
use crate::shear::{resolve_shear, ShearPlan, ShearSettings};
use crate::through_profile::{resolve_profile_line, ProfileLinePlan, ProfileSettings};
use crate::vibration::{advance_vibration, resolve_vibration, VibrationNeedle, VibrationProgress};
use crate::wall_saw::{WallSawTool, WallSawPass, WallSawPlan, plan_wall_saw_panel};
use semio_framework_3d_brep_engine::Brep;

`;
const targetBody=imports+moved.replaceAll("\nfn ","\npub fn ");
assert.equal(targetBody.slice(imports.length).replaceAll("\npub fn ","\nfn ").replace("\nfn profile_stock_supported(","\npub fn profile_stock_supported("),moved);
let next=once(once(before,early,"pub use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::profile_stock_supported;\n\n"),later,"");
const binding=next.split("\n").find(x=>x.startsWith("use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::{"));
assert(binding?.endsWith("};"));
next=once(next,binding,binding.slice(0,-2)+","+names.join(",")+"};");
for(const [line,keep] of [
    ["use crate::assembly_members::{horizontal_contact_height, member_placement_bounds};","use crate::assembly_members::horizontal_contact_height;"],
    ["use crate::through_profile::{resolve_profile_line, ProfileLinePlan, ProfileSettings};","use crate::through_profile::ProfileLinePlan;"],
    ["use crate::annular_drilling::{resolve_annular_drill, AnnularDrillPlan, AnnularDrillSettings};","use crate::annular_drilling::AnnularDrillPlan;"],
    ["use crate::band_saw::{resolve_band_saw, snap_band_saw_edge, BandSawPlan, BandSawSettings};","use crate::band_saw::{snap_band_saw_edge, BandSawPlan};"],
    ["use crate::press_brake::{resolve_air_bend, AirBendPlan, AirBendSettings};","use crate::press_brake::AirBendPlan;"],
    ["use crate::shear::{resolve_shear, ShearPlan, ShearSettings};","use crate::shear::ShearPlan;"],
    ["use crate::wall_saw::{WallSawTool,WallSawPass,WallSawPlan,plan_wall_saw_panel};","use crate::wall_saw::WallSawPlan;"],
    ["use crate::vibration::{advance_vibration, resolve_vibration, VibrationNeedle, VibrationProgress};","use crate::vibration::VibrationProgress;"],
]){
    const [namesInImport]=(line.match(/\{[^}]+\}/)??[]);
    const required=namesInImport?.slice(1,-1).split(",").map(x=>x.trim()).filter(x=>new RegExp("\\b"+x+"\\b").test(next.replace(line,"")))??[];
    if(required.some(x=>!new RegExp("\\b"+x+"\\b").test(keep))) continue;
    next=once(next,line,keep);
}
const oldOwner=await base(owner);
const moduleDecl="\n#[path = \"🔍️workcell/🦀️.rs\"]\nmod workcell;\npub use workcell::{profile_stock_supported,"+names.join(",")+"};\n";
assert(!(await Bun.file(target).exists()));
const plannedEdits=[[evaluation,before,next],[owner,oldOwner,oldOwner.trimEnd()+"\n"+moduleDecl],[target,null,targetBody]];
for(const [path,,value] of plannedEdits) {
    assert(Buffer.byteLength(resolve(path))<=256,path);
    const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
console.log("Process3D workcell binding source moved; "+Buffer.byteLength(moved)+" predicate bytes unchanged.");
export {plannedEdits};
