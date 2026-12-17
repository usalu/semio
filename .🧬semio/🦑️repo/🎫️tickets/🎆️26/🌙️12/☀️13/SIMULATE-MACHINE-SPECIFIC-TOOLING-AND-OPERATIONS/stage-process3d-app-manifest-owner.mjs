import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {dirname,relative,resolve} from "node:path";
import {cargoCompilerOutputPathsV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📏️paths/🟦️.ts";

const artifact="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d";
const editor=artifact+"/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const owner=editor+"/📜️manifest";
const name="p3d-app-manifest",parent="semio-s-artifact-process-process3d-editor";
const dependencies=[
    "semio-framework","semio-plugin","semio-s-artifact-process-process3d-io",
    "semio-s-artifact-process-process3d-kit","semio-s-artifact-process-process3d-model",
    "semio-s-artifact-process-process3d-modes","semio-s-artifact-process-process3d-panels","semio-ui-locale",
];
const manifest=owner+"/📦️packages/🦀️rust/Cargo.toml";
const relativePath=(from,to)=>relative(from,to).replaceAll("\\","/");
const mount=relativePath(artifact,dirname(manifest));
const plannedEdits=[];
const prefix=globalThis.process3dAppManifestPrefix;
function once(value,anchor,replacement) {
    assert.equal(value.split(anchor).length,2,anchor);
    return value.replace(anchor,()=>replacement);
}
async function edit(path,rewrite) {
    const before=prefix?.get(path)??await readFile(path,"utf8");
    plannedEdits.push([path,before,rewrite(before)]);
}

let declaration;
await edit(editor+"/🦀️.rs",value=>{
    const start=value.indexOf("pub fn create_process3d_app() -> AppDefinition {");
    const end=value.indexOf("//#endregion 🔖️Manifest",start);
    assert(start>=0&&end>start);
    declaration=value.slice(start,end);
    assert(declaration.endsWith("}\n"));
    return value.slice(0,start)+
        "pub fn create_process3d_app() -> AppDefinition {\n"+
        "    p3d_app_manifest::build(Process3dPlayApp::config_spec(), process3d_io())\n}\n"+value.slice(end);
});
const library=`//! 🧱️ Process3D editor manifest built solely from its declared surfaces and controls.
use semio_framework::InteractiveJobClassification;
use semio_plugin::{
    ActionArgDef, ActionArgOption, ActionDefinition, ActionKind, AppDefinition, AppIo,
    ArtifactKindSpec, CommandDefinition, ConfigSpec, Editor, InteractionRef, MediaClass, MediaForm,
    MediaType, OsMediaCapability, UtilityCategory, UtilityDefinition,
};
use semio_s_artifact_process_process3d_kit::{
    internal_command, PROCESS3D_EXAMPLE_CONCRETE_FOREST, PROCESS3D_EXAMPLE_DEMO,
    PROCESS3D_EXAMPLE_PLATE, PROCESS3D_INTERACTION_DOMAIN,
};
use semio_s_artifact_process_process3d_modes as edit;
use semio_s_artifact_process_process3d_modes::windows::workpiece;
use semio_s_artifact_process_process3d_panels::{
    catalogue, document as document_panel, inspection, workshop as workshop_panel,
};
use semio_ui_locale::LocalizedLabel;

/// 🔨️ Composes the app's metadata with its typed settings and media ports.
`+once(once(once(declaration,
    "pub fn create_process3d_app() -> AppDefinition {","pub fn build(config: ConfigSpec, io: AppIo) -> AppDefinition {"),
    ".config(Process3dPlayApp::config_spec())",".config(config)"),
    ".io(process3d_io())",".io(io)");
const source=owner+"/🦀️.rs";
assert(!(await Bun.file(source).exists()));
plannedEdits.push([source,null,library]);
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
    "description = \"Process3D editor application manifest\"\n\n[package.metadata.semio]\nrole = \"library\"\n\n[lints]\nworkspace = true\n"+
    "\n[lib]\nname = \"p3d_app_manifest\"\npath = \"../../🦀️.rs\"\n\n[dependencies]\n"+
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
    const paths=cargoCompilerOutputPathsV1(base,{packageName:name,crateName:"p3d_app_manifest",profile:"prototype",platform},flavor);
    assert(paths.every(path=>path.length<=256),base+" "+platform);
}
console.log("Process3D editor manifest prospectively moved across "+plannedEdits.length+" guarded paths.");
export {plannedEdits};
