import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";

const artifact="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d";
const root=artifact+"/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences";
const inference=root+"/🦀️.rs",rules=root+"/📋️capability-rules";
const owner=rules+"/🦀️.rs",target=rules+"/📏️tool-metrics/🦀️.rs";
const prefix=globalThis.process3dToolMetricsPrefix;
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
const before=await base(inference);
const bounds=range(before,"/// 📏️ Checks the model-owned swept bounds","fn tool_solid_for_measure(");
const metrics=range(before,"fn solid_volume(","/// 📏️ Applies workshop edge rules to the complete capsule footprint.");
const names=["validate_routed_pass","tool_volume","estimate_duration_seconds","wet_cure_covers_stock","stock_extent","validation_context_for_stock","routed_segment_path","routed_measure_for_capability"];
const imports=`//! 📏️ Derives local stock and tool metrics for workshop validation and time estimates.
use semio_framework_3d_brep_engine::{Brep, BrepKernel};
use semio_s_artifact_process_process3d_machine_planning::{band_saw,curing};
use semio_s_artifact_process_process3d_model::snapshot::{Capability, MeasureRecipe, Pose, ProcessMeasure, Stock, WorkingSolid, parameter_value};
use crate::{ValidationContext, blocks, evaluate_capability, parameter_range_outcomes};

`;
const targetBody=imports+bounds+metrics.replace("crate::curing::","curing::");
assert.equal(targetBody.slice(imports.length).replace("curing::covers_aligned_footprint","crate::curing::covers_aligned_footprint"),bounds+metrics);
const next=once(once(before,bounds,""),metrics,"pub use process3d_capability_rules::{"+names.join(",")+"};\n\n");
const oldOwner=await base(owner);
const moduleDecl="\n#[path = \"📏️tool-metrics/🦀️.rs\"]\nmod tool_metrics;\npub use tool_metrics::{"+names.join(",")+"};\n";
assert(!(await Bun.file(target).exists()));
const plannedEdits=[[inference,before,next],[owner,oldOwner,oldOwner.trimEnd()+"\n"+moduleDecl],[target,null,targetBody]];
const manifest=rules+"/📦️packages/🦀️rust/Cargo.toml";
const manifestBefore=await base(manifest),decl="semio-framework-3d-brep-engine";
plannedEdits.push([manifest,manifestBefore,once(manifestBefore,"[dependencies]\n","[dependencies]\n"+decl+" = { workspace = true }\n")]);
for(const path of [artifact+"/Cargo.lock","🌎️hub/Cargo.lock"]){
    const value=await base(path);
    const anchor='name = "process3d-capability-rules"\nversion = "0.1.0"\ndependencies = [\n';
    plannedEdits.push([path,value,once(value,anchor,anchor+' "'+decl+'",\n')]);
}
for(const [path,,value] of plannedEdits) {
    assert(Buffer.byteLength(resolve(path))<=256,path);
    if(!path.endsWith(".rs")){Bun.TOML.parse(value);continue;}
    const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
console.log("Process3D workshop metrics moved; "+Buffer.byteLength(bounds+metrics)+" calibration source bytes preserved.");
export {plannedEdits};
