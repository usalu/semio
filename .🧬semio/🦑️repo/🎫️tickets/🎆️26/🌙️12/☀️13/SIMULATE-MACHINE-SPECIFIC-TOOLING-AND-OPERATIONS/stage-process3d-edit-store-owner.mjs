import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, relative, resolve } from "node:path";
import { cargoCompilerOutputPathsV1 } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📏️paths/🟦️.ts";

const artifact="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d";
const editor=artifact+"/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const owner=editor+"/📬️store-preparation";
const name="process3d-edit-store", parent="semio-s-artifact-process-process3d-editor";
const dependencies=[
    "semio-framework-diagnostic","semio-framework-value","semio-framework-value-native-owned",
    "semio-os-kernel","semio-plugin","semio-s-artifact-process-process3d-config",
    "semio-s-artifact-process-process3d-host","semio-s-artifact-process-process3d-kit",
    "semio-s-artifact-process-process3d-model","semio-s-artifact-process-process3d-mutations",
];
const manifest=owner+"/📦️packages/🦀️rust/Cargo.toml";
const relativePath=(from,to)=>relative(from,to).replaceAll("\\","/");
const mount=relativePath(artifact,dirname(manifest));
const plannedEdits=[];
function once(value,anchor,replacement) {
    assert.equal(value.split(anchor).length,2,anchor);
    return value.replace(anchor,()=>replacement);
}
async function edit(path,rewrite) {
    const before=await readFile(path,"utf8");
    plannedEdits.push([path,before,rewrite(before)]);
}

const retained=editor+"/🧵️retained-commands/🦀️.rs";
const raw="pub(super) const PROCESS3D_RETAINED_RAW_BYTES: usize = 8_192;\n";
const sizes=`/// 📏️ Everything the retained config holds APART from the contributions pack — engagement text and
/// the sun colour. Unchanged; the contributions lane is priced separately below.
const PROCESS3D_CONFIG_FILTER_STORE_BYTES: usize = 16_384;

pub(super) const PROCESS3D_CONFIG_STORE_MAXIMUM_BYTES: usize = PROCESS3D_CONFIG_FILTER_STORE_BYTES + PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES;
`;
await edit(retained,value=>once(once(value,raw,""),sizes,""));
await edit(owner+"/🦀️.rs",value=>once(value,"use super::*;\n",`extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_s_artifact_process_process3d_config::{
    Process3dConfig, Process3dConfigMutation, Process3dConfigSetCamera, Process3dConfigSetContributions,
    Process3dConfigSetCursor, Process3dConfigSetEngagementInput, Process3dConfigSetIsolated,
    Process3dConfigSetSun, Process3dConfigSetUtilityRequest,
};
use semio_s_artifact_process_process3d_kit::PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES;
use semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot;
use semio_s_artifact_process_process3d_mutations::Process3dMutation;

`+raw.replace("pub(super)","pub")+sizes.replace("pub(super) ",""))
    .replaceAll("pub(crate) ","pub ")
    .replace("pub(super) struct Process3dConfigStorePreparationFactory","pub struct Process3dConfigStorePreparationFactory")
    .replace("pub(super) checkpoint:","checkpoint:"));
await edit(editor+"/🦀️.rs",value=>once(value,'#[path = "📬️store-preparation/🦀️.rs"]\nmod store_preparation;',"use process3d_edit_store as store_preparation;"));
await edit(editor+"/📦️packages/🦀️rust/Cargo.toml",value=>once(value,"[dependencies]\n","[dependencies]\n"+name+" = { workspace = true }\n"));
await edit(artifact+"/Cargo.toml",value=>{
    const adjacent='    "'+relativePath(artifact,editor+"/📦️packages/🦀️rust")+'",';
    value=once(value,adjacent,adjacent+'\n    "'+mount+'",');
    const locate="[workspace.dependencies."+parent+"]";
    return once(value,locate,"[workspace.dependencies."+name+"]\npath = "+JSON.stringify(mount)+"\n\n"+locate);
});
for(const lock of [artifact+"/Cargo.lock","🌎️hub/Cargo.lock"]) await edit(lock,value=>{
    const parentHead='name = "'+parent+'"\nversion = "0.1.0"\ndependencies = [\n';
    value=once(value,parentHead,parentHead+' "'+name+'",\n');
    const next=Array.from(value.matchAll(/\[\[package\]\]\nname = "([^"]+)"/g)).find(row=>row[1]>name);
    assert(next);
    return value.slice(0,next.index)+'[[package]]\nname = "'+name+'"\nversion = "0.1.0"\ndependencies = [\n'+dependencies.map(dep=>' "'+dep+'",\n').join("")+']\n\n'+value.slice(next.index);
});
assert(!(await Bun.file(manifest).exists()));
plannedEdits.push([manifest,null,
    "[package]\nworkspace = "+JSON.stringify(relativePath(dirname(manifest),artifact))+
    "\nname = "+JSON.stringify(name)+"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\n"+
    "description = \"Process3D editor store preparation\"\n\n[package.metadata.semio]\nrole = \"library\"\n\n[lints]\nworkspace = true\n"+
    "\n[lib]\nname = \"process3d_edit_store\"\npath = \"../../🦀️.rs\"\n\n[dependencies]\n"+
    dependencies.map(dep=>dep+" = { workspace = true }\n").join(""),
]);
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
    const paths=cargoCompilerOutputPathsV1(base,{packageName:name,crateName:"process3d_edit_store",profile:"prototype",platform},flavor);
    assert(paths.every(path=>path.length<=256),base+" "+platform);
}
console.log("Editor store preparation prospectively moved across "+plannedEdits.length+" guarded paths.");
export { plannedEdits };
