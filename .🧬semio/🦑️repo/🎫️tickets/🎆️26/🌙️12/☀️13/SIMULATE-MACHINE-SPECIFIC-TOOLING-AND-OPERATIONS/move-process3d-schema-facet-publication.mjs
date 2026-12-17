import assert from "node:assert/strict";
import { readFile,writeFile } from "node:fs/promises";
import { relative } from "node:path";
const snapshot="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const root=snapshot.slice(0,snapshot.indexOf("🏅️standards/"));
const out=[];
const facets=[];
for(const [part,name] of [["","ARTIFACT_LEAVES"],["📸️snapshot/","SNAPSHOT_LEAVES"]]){
  const file=snapshot+part+"🦀️.rs", before=await readFile(file,"utf8");
  const lines=before.trimEnd().split("\n");
  const source=lines.pop();
  assert(source?.startsWith("pub const "+name),file);
  const doc=lines.pop();
  assert(doc?.startsWith("///"),file);
  const prefix=relative(root,snapshot+part)+"/";
  facets.push(doc+"\n"+source.replaceAll('include_str!("','include_str!("'+prefix).replace("pub const","const"));
  out.push([file,before,lines.join("\n").trimEnd()+"\n"]);
}
const owner=root+"🦀️.rs",before=await readFile(owner,"utf8");
let after=before.replace("semio_s_artifact_process_process3d_model::ARTIFACT_LEAVES","ARTIFACT_LEAVES")
  .replace("semio_s_artifact_process_process3d_model::snapshot::SNAPSHOT_LEAVES","SNAPSHOT_LEAVES").trimEnd()+"\n\n"+facets.join("\n\n")+"\n";
assert(!after.includes("process3d_model::ARTIFACT_LEAVES"));
out.push([owner,before,after]);
const manifest=snapshot+"📦️packages/🦀️rust/Cargo.toml";
const original=await readFile(manifest,"utf8");
const nativeDependency='semio-framework-schema-registry = { workspace = true }\n';
assert.equal(original.split(nativeDependency).length,2);
out.push([manifest,original,original.replace(nativeDependency,"")]);
const find=Bun.spawn(["git","-c","core.quotepath=false","grep","-l","name = \"semio-s-artifact-process-process3d-model\"","--","**/Cargo.lock","Cargo.lock"],{stdout:"pipe"});
const locks=(await new Response(find.stdout).text()).trim().split("\n");
assert.equal(await find.exited,0);
for(const lock of locks){
  const before=await readFile(lock,"utf8");
  const rows=before.split("[[package]]");
  const model=rows.findIndex(s=>s.includes('name = "semio-s-artifact-process-process3d-model"'));
  assert(model>0);
  const dependency=' "semio-framework-schema-registry",\n';
  assert.equal(rows[model].split(dependency).length,2,lock);
  rows[model]=rows[model].replace(dependency,"");
  out.push([lock,before,rows.join("[[package]]")]);
}
if(Bun.argv.includes("--apply")){
  for(const [file,before] of out)assert.equal(await readFile(file,"utf8"),before,file);
  for(const [file,before,after] of out){assert.equal(await readFile(file,"utf8"),before,file);await writeFile(file,after);}
}
console.log((Bun.argv.includes("--apply")?"Moved":"Verified prospective move of")+" artifact schema publication to its consumer in "+out.length+" files");
