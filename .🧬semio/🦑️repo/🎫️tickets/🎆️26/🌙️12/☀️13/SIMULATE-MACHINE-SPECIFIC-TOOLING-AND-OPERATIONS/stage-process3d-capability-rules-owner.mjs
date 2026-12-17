import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, relative, resolve } from "node:path";
import { cargoCompilerOutputPathsV1 } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📏️paths/🟦️.ts";

const artifact="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d";
const inference=artifact+"/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences";
const owner=inference+"/📋️capability-rules";
const parent="semio-s-artifact-process-process3d-inferences", crate="process3d-capability-rules";
const dependencies=[
    "semio-framework-value","semio-framework-value-derive",
    "semio-s-artifact-process-process3d-machine-planning","semio-s-artifact-process-process3d-model",
    "semio-s-artifact-stdio-semio-brep","semio-ui-locale",
];
const source=owner+"/🦀️.rs", manifest=owner+"/📦️packages/🦀️rust/Cargo.toml";
const cleanRelative=(from,to)=>relative(from,to).replaceAll("\\","/");
const mount=cleanRelative(artifact,dirname(manifest));
const inferSource=inference+"/🦀️.rs";
const plannedEdits=[];
function once(value,anchor,replacement) {
    assert.equal(value.split(anchor).length,2,anchor);
    return value.replace(anchor,()=>replacement);
}
async function edit(path,rewrite) {
    const before=await readFile(path,"utf8");
    plannedEdits.push([path,before,rewrite(before)]);
}

const before=await readFile(inferSource,"utf8");
const opening="//#region 🔖️CapabilityValidation\n";
const start=before.indexOf(opening), end=before.indexOf("fn solid_volume(",start);
assert(start>=0&&end>start);
const ruleText=before.slice(start+opening.length,end);
assert(!ruleText.includes("crate::"),"rules depend on inference internals");
const rules=`//! 📋️ Workshop capability resolution, rule validation and placement metrics.
#[path = "../📦bounds/🦀️.rs"]
pub mod bounds;

use bounds::point_in_pose;
use semio_s_artifact_process_process3d_machine_planning::{
    angle_grinder, biscuit_joiner, chain_bar, circular, cold_saw, curing_compound, dado,
    diamond_wire, floor_saw, forstner_bore, hollow_chisel_mortiser, horizontal_band,
    pillar_counterbore, planer, plunge_groove, pocket_jig, sliding_miter, table_rip, wall_chaser, wall_saw,
};
use semio_s_artifact_process_process3d_model::snapshot::{
    Capability, CatalogText, Comparison, MeasureRecipe, ParameterUnit, Pose, RuleOperand, RuleSeverity,
    StockQuantity, Workshop, WorkshopMachine, parameter_of, parameter_value,
};
use semio_ui_locale::Locale;

`+ruleText.trimEnd()+"\n";
for(const path of [source,manifest]) assert(!(await Bun.file(path).exists()),path);
plannedEdits.push([source,null,rules]);
plannedEdits.push([manifest,null,
    "[package]\nworkspace = "+JSON.stringify(cleanRelative(dirname(manifest),artifact))+
    "\nname = "+JSON.stringify(crate)+"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\n"+
    "description = \"Process3D workshop capability validation\"\n\n[package.metadata.semio]\nrole = \"library\"\n\n[lints]\nworkspace = true\n"+
    "\n[lib]\nname = \"process3d_capability_rules\"\npath = \"../../🦀️.rs\"\n\n[dependencies]\n"+
    dependencies.map(dep=>dep+" = { workspace = true }\n").join(""),
]);
let after=before.slice(0,start)+opening+before.slice(end);
after=once(after,`#[path = "."]
pub mod bounds {
    #[path = "📦bounds/🦀️.rs"]
    mod component;
    pub use component::*;
}`,
"pub use process3d_capability_rules::bounds;");
after=once(after,
    "pub use semio_s_artifact_process_process3d_model::snapshot::{measure_for_capability, parameter_of, parameter_value};",
    "pub use process3d_capability_rules::{"+[...ruleText.matchAll(/^(?:pub fn|pub struct)\s+(\w+)/gm)].map(([,name])=>name).join(", ")+"};\n"+
    "pub use semio_s_artifact_process_process3d_model::snapshot::{measure_for_capability, parameter_of, parameter_value};");
after=once(after,
    "use semio_s_artifact_process_process3d_model::snapshot::{Capability, CatalogText, Comparison, MeasureRecipe, ParameterUnit, Pose, Process3dSnapshot, ProcessMeasure, ProcessWorkingScene, RuleOperand, RuleSeverity, Stock, StockQuantity, WorkingSolid, Workshop, WorkshopMachine};\nuse semio_ui_locale::Locale;",
    "use semio_s_artifact_process_process3d_model::snapshot::{Capability, MeasureRecipe, Pose, Process3dSnapshot, ProcessMeasure, ProcessWorkingScene, Stock, WorkingSolid};");
plannedEdits.push([inferSource,before,after]);
await edit(inference+"/📦️packages/🦀️rust/Cargo.toml",s=>once(s,"[dependencies]\n","[dependencies]\n"+crate+" = { workspace = true }\n"));
await edit(artifact+"/Cargo.toml",s=>{
    const adjacent='    "'+cleanRelative(artifact,inference+"/📦️packages/🦀️rust")+'",';
    s=once(s,adjacent,adjacent+'\n    "'+mount+'",');
    const location="[workspace.dependencies."+parent+"]";
    return once(s,location,"[workspace.dependencies."+crate+"]\npath = "+JSON.stringify(mount)+"\n\n"+location);
});
for(const lock of [artifact+"/Cargo.lock","🌎️hub/Cargo.lock"]) await edit(lock,s=>{
    const parentHead='name = "'+parent+'"\nversion = "0.1.0"\ndependencies = [\n';
    s=once(s,parentHead,parentHead+' "'+crate+'",\n');
    const next=Array.from(s.matchAll(/\[\[package\]\]\nname = "([^"]+)"/g)).find(row=>row[1]>crate);
    assert(next);
    return s.slice(0,next.index)+'[[package]]\nname = "'+crate+'"\nversion = "0.1.0"\ndependencies = [\n'+dependencies.map(dep=>' "'+dep+'",\n').join("")+']\n\n'+s.slice(next.index);
});
for(const [path,,value] of plannedEdits){
    assert(Buffer.byteLength(resolve(path))<=256,path);
    if(path.endsWith(".lock")||path.endsWith(".toml")) Bun.TOML.parse(value);
    if(!path.endsWith(".rs")) continue;
    const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
for(const [flavor,base] of [
    ["posix","/Users/ueli/Library/Caches/semio/state/3f08bbea/b/r/m/u/l/pa6158/b"],["posix","/workspace/semio/.cache/b/r/m/u/l/pa6158/b"],["win32","C:\\semio\\.cache\\b\\r\\m\\u\\l\\pa6158\\b"],
]) for(const platform of [null,"wasm32-wasip2"]){
    const paths=cargoCompilerOutputPathsV1(base,{packageName:crate,crateName:"process3d_capability_rules",profile:"prototype",platform},flavor);
    assert(paths.every(path=>path.length<=256),base+" "+platform);
}
console.log("Capability rules carve staged with "+(Buffer.byteLength(before)-Buffer.byteLength(after))+" inference bytes released.");
export { plannedEdits };
