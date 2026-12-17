import assert from "node:assert/strict";
import { mkdir,readFile,writeFile } from "node:fs/promises";
import {dirname,relative,resolve} from "node:path";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d",subset="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any";
const schema=subset+"/🧬️schema", records=schema+"/📸️snapshot/🧱️records";
const sources=schema+"/🗣️sources", manifest=sources+"/📦️packages/🦀️rust/Cargo.toml";
const artifact="semio-s-artifact-process-process3d", name=artifact+"-artifact-sources", ns=name.replaceAll("-","_");
const registry="semio-framework-schema-registry";
const edits=[];
const once=(text,old,next)=>{assert.equal(text.split(old).length,2,old);return text.replace(old,next);};
async function edit(path,transform){
    const before=await readFile(path,"utf8");edits.push([path,before,transform(before)]);
}
async function add(path,value){
    assert(resolve(path).length<=256,path);assert(!(await Bun.file(path).exists()),path);edits.push([path,null,value]);
}
const docs=await readFile(records+"/🦀️.rs","utf8");
const docStart=docs.indexOf("/// 🧬️ The artifact facet");assert(docStart>=0);
const leaf=docs.slice(docStart).trimEnd();
const code="//! 🗣️ Published Rust, TypeScript, GraphQL, JSON Schema and Protobuf artifact source.\n\n"+leaf.replaceAll('include_str!("../../','include_str!("../')+"\n";
await add(sources+"/🦀️.rs",code);
const workPath=relative(root,dirname(manifest)).replaceAll("\\","/");
const workspace=relative(dirname(manifest),root).replaceAll("\\","/");
await add(manifest,'[package]\nworkspace = "'+workspace+'"\nname = "'+name+'"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\ndescription = "Published Process3D artifact schema sources"\n\n[package.metadata.semio]\nrole = "library"\n\n[lints]\nworkspace = true\n\n[lib]\npath = "../../🦀️.rs"\n\n[dependencies]\n'+registry+' = { workspace = true }\n');
await edit(records+"/🦀️.rs",s=>once(s,leaf+"\n","").trimEnd()+"\n");
await edit(records+"/📦️packages/🦀️rust/Cargo.toml",s=>once(s,registry+" = { workspace = true }\n",""));
await edit(schema+"/🦀️.rs",s=>once(s,"pub use semio_s_artifact_process_process3d_records::ARTIFACT_LEAVES;\n",""));
await edit(root+"/🦀️.rs",s=>once(s,"semio_s_artifact_process_process3d_model::ARTIFACT_LEAVES",ns+"::ARTIFACT_LEAVES"));
await edit(root+"/📦️packages/🦀️rust/Cargo.toml",s=>once(s,"[dependencies]\n","[dependencies]\n"+name+" = { workspace = true }\n"));
await edit(root+"/Cargo.toml",s=>{
    const existing="    \""+relative(root,schema+"/📦️packages/🦀️rust").replaceAll("\\","/")+"\",";
    s=once(s,existing,existing+'\n    "'+workPath+'",');
    const marker="[workspace.dependencies."+artifact+"-records]";
    return once(s,marker,"[workspace.dependencies."+name+"]\npath = \""+workPath+"\"\n\n"+marker);
});
for(const p of [root+"/Cargo.lock","🌎️hub/Cargo.lock"]) await edit(p,s=>{
    const alter=(src,dependency,transform)=>{
        const i=src.indexOf('name = "'+dependency+'"\n'),e=src.indexOf("[[package]]",i);
        assert(i>=0&&e>i,dependency);
        return src.slice(0,i)+transform(src.slice(i,e))+src.slice(e);
    };
    s=alter(s,artifact,section=>once(section,' "'+artifact+'-editor",',' "'+name+'",\n "'+artifact+'-editor",'));
    s=alter(s,artifact+"-records",section=>once(section,' "'+registry+'",\n',""));
    const next=Array.from(s.matchAll(/\[\[package\]\]\nname = "([^"]+)"/g)).find(m=>m[1]>name);
    assert(next);
    return s.slice(0,next.index)+'[[package]]\nname = "'+name+'"\nversion = "0.1.0"\ndependencies = [\n "'+registry+'",\n]\n\n'+s.slice(next.index);
});
const bytes=(await Promise.all(Array.from(code.matchAll(/include_str!\("\.\.\/([^"]+)"\)/g),m=>readFile(schema+"/"+m[1])))).reduce((count,b)=>count+b.byteLength,Buffer.byteLength(code));
assert(bytes<262144);
for(const [path,before,after] of edits){
    if(path.endsWith(".lock")||path.endsWith(".toml")) Bun.TOML.parse(after);
    if(!Bun.argv.includes("--apply")) continue;
    if(before===null){
        await mkdir(dirname(path),{recursive:true});await writeFile(path,after,{flag:"wx"});
    }else{
        assert.equal(await readFile(path,"utf8"),before,path);await writeFile(path,after);
    }
}
console.log(JSON.stringify({artifactPublicationBytes:bytes,paths:edits.length,applied:Bun.argv.includes("--apply")}));
