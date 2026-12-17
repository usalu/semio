import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, relative, resolve } from "node:path";
import { cargoCompilerOutputPathsV1 } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📏️paths/🟦️.ts";

const artifact = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d";
const schema = artifact + "/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema";
const sources = schema + "/🗣️sources";
const json = sources + "/🔣️json";
const manifest = json + "/📦️packages/🦀️rust/Cargo.toml";
const crate = "process3d-artifact-json";
const parent = "semio-s-artifact-process-process3d-artifact-sources";
const relativePath = (from,to)=>relative(from,to).replaceAll("\\","/");
const mount = relativePath(artifact,dirname(manifest));
const edits = [];
const once = (source,anchor,next) => {
    assert.equal(source.split(anchor).length,2,anchor);
    return source.replace(anchor,() => next);
};
async function edit(path,rewrite) {
    const before = await readFile(path,"utf8");
    edits.push([path,before,rewrite(before)]);
}

const source = json+"/🦀️.rs";
assert(!(await Bun.file(source).exists()));
assert(!(await Bun.file(manifest).exists()));
assert.equal(resolve(json,"../../🔣️.json"),resolve(schema,"🔣️.json"));
edits.push([source,null,'//! 🔣️ Canonical Process3D artifact JSON Schema.\n\n/// 📚️ Published JSON Schema bytes from the artifact authority.\npub const JSON_SCHEMA: &str = include_str!("../../🔣️.json");\n']);
edits.push([manifest,null,'[package]\nworkspace = "'+relativePath(dirname(manifest),artifact)+'"\nname = "'+crate+'"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\n' +
    'description = "Published Process3D artifact JSON Schema"\n\n[package.metadata.semio]\nrole = "library"\n\n[lints]\nworkspace = true\n\n[lib]\nname = "process3d_artifact_json"\npath = "../../🦀️.rs"\n']);
await edit(sources+"/🦀️.rs",value=>once(value,'json_schema: include_str!("../🔣️.json")','json_schema: process3d_artifact_json::JSON_SCHEMA'));
await edit(sources+"/📦️packages/🦀️rust/Cargo.toml",value=>once(value,"[dependencies]\n","[dependencies]\n"+crate+" = { workspace = true }\n"));
await edit(artifact+"/Cargo.toml",value=>{
    const row='    "'+relativePath(artifact,sources+"/📦️packages/🦀️rust")+'",';
    value=once(value,row,row+'\n    "'+mount+'",');
    const anchor="[workspace.dependencies."+parent+"]";
    return once(value,anchor,"[workspace.dependencies."+crate+"]\npath = "+JSON.stringify(mount)+"\n\n"+anchor);
});
for(const lock of [artifact+"/Cargo.lock","🌎️hub/Cargo.lock"]){
    await edit(lock,value=>{
        const head='name = "'+parent+'"\nversion = "0.1.0"\ndependencies = [\n';
        value=once(value,head,head+' "'+crate+'",\n');
        const next=Array.from(value.matchAll(/\[\[package\]\]\nname = "([^"]+)"/g)).find(row=>row[1]>crate);
        assert(next);
        return value.slice(0,next.index)+'[[package]]\nname = "'+crate+'"\nversion = "0.1.0"\n\n'+value.slice(next.index);
    });
}
for(const [path,,value] of edits){
    assert(Buffer.byteLength(resolve(path))<=256,path);
    if(path.endsWith(".lock")||path.endsWith(".toml")) Bun.TOML.parse(value);
    if(!path.endsWith(".rs")) continue;
    const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{
        stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe",
    });
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
const compilerRoots = [
    ["posix","/Users/ueli/Library/Caches/semio/state/3f08bbea/b/r/m/u/l/pa6158/b"],
    ["posix","/workspace/semio/.cache/b/r/m/u/l/pa6158/b"],
    ["win32","C:\\semio\\.cache\\b\\r\\m\\u\\l\\pa6158\\b"],
];
for(const [flavor,base] of compilerRoots) for(const platform of [null,"wasm32-wasip2"]){
    const paths=cargoCompilerOutputPathsV1(base,{packageName:crate,crateName:"process3d_artifact_json",profile:"prototype",platform},flavor);
    assert(paths.every(path=>path.length<=256),base+" "+platform);
}
const currentBytes = (await readFile(schema+"/🔣️.json")).byteLength;
console.log("Artifact JSON Schema moved prospectively across "+edits.length+" paths; member owns "+currentBytes+" source bytes.");
export const plannedEdits=edits;
