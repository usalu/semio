import assert from "node:assert/strict";
import { mkdir,readFile,writeFile } from "node:fs/promises";
import {dirname,relative,resolve} from "node:path";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d",subset="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any";
const schema=subset+"/🧬️schema",snap=schema+"/📸️snapshot", module=snap+"/🔀️flow-and-scene-converters/🦀️.rs";
const converters=snap+"/🌉️converters", manifest=converters+"/📦️packages/🦀️rust/Cargo.toml";
const name="semio-s-artifact-process-process3d-snapshot-converters", ns=name.replaceAll("-","_");
const dependencies=["base64_codec","semio-framework-3d-brep-engine","semio-framework-artifact-reference","semio-framework-pack","semio-framework-pack-json","semio-framework-value","semio-os-kernel","semio-s-artifact-process-process3d-records","semio-s-artifact-process-process3d-reference-solids","semio-s-artifact-stdio-semio-base","semio-s-artifact-stdio-semio-brep","semio-s-artifact-stdio-semio-flow","semio-s-artifact-stdio-step","serde_json"];
const edits=[];
const once=(text,old,next)=>{assert.equal(text.split(old).length,2,old);return text.replace(old,next);};
async function edit(path,transform){
    const before=await readFile(path,"utf8"); edits.push([path,before,transform(before)]);
}
async function add(path,value){
    assert(resolve(path).length<=256,path);assert(!(await Bun.file(path).exists()),path);edits.push([path,null,value]);
}
const decode=await readFile(module,"utf8"), start=decode.indexOf("//#region 🔖️FlowConverters"), marker="//#endregion 🔖️FlowConverters", end=decode.indexOf(marker)+marker.length;
assert(start>=0&&end>start);
const extracted=decode.slice(start,end);
assert(!/\b(?:pub\(crate\)|super::|crate::)/.test(extracted));
assert(Buffer.byteLength(extracted)>54000);
await add(converters+"/🦀️.rs", '//! 🌉️ Converts individual Process3D B-Rep solids and Flow steps independently of the enclosing document.\n\nextern crate semio_os_kernel as store;\nextern crate semio_framework_pack as pack;\n\npub use semio_s_artifact_process_process3d_records::document_records;\n\n#[path = "../🧱️brep-converters/🦀️.rs"]\npub mod brep_converters;\n#[path = "../🔀️flow-steps/🦀️.rs"]\npub mod flow_steps;\n');
const imports='//! 🔀️ Converts Process3D timeline steps and their producer edges to and from Flow.\n\nuse super::document_records::{piece_producer, AssumedVacuumHold, ChainBarFamily, Pose, ProcessMeasure, ProcessStep, ProfileProcess, StepOrigin, StockMaterial, WorkingSolid};\nuse semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;\nuse semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowEdge, FlowNode, FlowParam, PortRef, SemioFlowSnapshot, STDIO_SEMIOFLOW_DOCUMENT_SCHEMA};\nuse crate::store;\n\n';
await add(snap+"/🔀️flow-steps/🦀️.rs",imports+extracted+"\n");
await add(manifest,'[package]\nworkspace = "'+relative(dirname(manifest),root).replaceAll("\\","/")+'"\nname = "'+name+'"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\ndescription = "Pure Process3D B-Rep and Flow snapshot converters"\n\n[package.metadata.semio]\nrole = "library"\n\n[lints]\nworkspace = true\n\n[lib]\npath = "../../🦀️.rs"\n\n[dependencies]\n'+dependencies.map(d=>d+' = { workspace = true }').join("\n")+"\n");
await edit(module,s=>{
    assert.equal(s,decode);
    s=once(s,extracted,'pub use '+ns+'::flow_steps::{flow_child_handle, flow_node_from_process_step, flow_snapshot_for_steps, process_step_from_flow_node, process_steps_from_flow_snapshot};');
    s=once(s,'use super::document_records::{piece_id, piece_producer, AssumedVacuumHold, ChainBarFamily, Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, ProfileProcess, StepOrigin, StockMaterial, WorkingSolid};','use super::document_records::{piece_id, ProcessMeasure, ProcessStep, ProcessWorkingScene, WorkingSolid};');
    s=once(s,'use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;\n','');
    return once(s,'use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowEdge, FlowNode, FlowParam, PortRef, SemioFlowSnapshot, STDIO_SEMIOFLOW_DOCUMENT_SCHEMA};','use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;');
});
await edit(snap+"/🦀️.rs",s=>once(s,'#[path = "🧱️brep-converters/🦀️.rs"]\nmod brep_converters;', 'use '+ns+'::brep_converters;'));
await edit(schema+"/📦️packages/🦀️rust/Cargo.toml",s=>once(s,"[dependencies]\n","[dependencies]\n"+name+" = { workspace = true }\n"));
const workPath=relative(root,dirname(manifest)).replaceAll("\\","/");
await edit(root+"/Cargo.toml",s=>{
    const existing="    \""+relative(root,snap+"/🗣️sources/📦️packages/🦀️rust").replaceAll("\\","/")+"\",";
    s=once(s,existing,existing+'\n    "'+workPath+'",');
    return once(s,"[workspace.dependencies."+name.replace("converters","sources")+"]", "[workspace.dependencies."+name+"]\npath = \""+workPath+"\"\n\n[workspace.dependencies."+name.replace("converters","sources")+"]");
});
await edit(root+"/🦀️.rs",s=>{
    const source=relative(root,module).replaceAll("\\","/");
    return once(s,'include_str!("'+source+'"))','include_str!("'+source+'"), include_str!("'+relative(root,snap+"/🔀️flow-steps/🦀️.rs").replaceAll("\\","/")+'"))');
});
for(const path of [root+"/Cargo.lock","🌎️hub/Cargo.lock"]) await edit(path,s=>{
    const i=s.indexOf('name = "semio-s-artifact-process-process3d-model"\n'), e=s.indexOf("[[package]]",i);
    assert(i>=0&&e>i);
    s=s.slice(0,i)+once(s.slice(i,e),' "semio-s-artifact-process-process3d-snapshot-sources",',' "'+name+'",\n "semio-s-artifact-process-process3d-snapshot-sources",')+s.slice(e);
    const next=Array.from(s.matchAll(/\[\[package\]\]\nname = "([^"]+)"/g)).find(m=>m[1]>name);
    assert(next);
    return s.slice(0,next.index)+'[[package]]\nname = "'+name+'"\nversion = "0.1.0"\ndependencies = [\n'+dependencies.map(d=>d==="base64_codec"?"semio-framework-io-base64":d).sort().map(d=>' "'+d+'",').join("\n")+'\n]\n\n'+s.slice(next.index);
});
for(const [path,before,after] of edits){
    if(path.endsWith(".lock")||path.endsWith(".toml")) Bun.TOML.parse(after);
    if(!Bun.argv.includes("--apply")) continue;
    if(before===null){
        await mkdir(dirname(path),{recursive:true});await writeFile(path,after,{flag:"wx"});
    }else{
        assert.equal(await readFile(path,"utf8"),before,path);await writeFile(path,after);
    }
}
console.log(JSON.stringify({extractedFlow:Buffer.byteLength(extracted),paths:edits.length,applied:Bun.argv.includes("--apply")}));
