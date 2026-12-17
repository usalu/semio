import assert from "node:assert/strict";
import {readFile,writeFile} from "node:fs/promises";
import {relative,dirname} from "node:path";
const schema="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema";
const records=schema+"/📸️snapshot/🧱️records/🦀️.rs";
const artifact=schema.slice(0,schema.indexOf("/🏅️standards/"))+"/🦀️.rs";
const before=await readFile(artifact,"utf8");
const doc="/// 🧬️ The artifact facet's schema leaves";
const start=before.indexOf(doc), end=before.indexOf("\n\n",start);
assert(start>=0&&end>start,"artifact facet block");
const old=before.slice(start,end);
const prefix=relative(dirname(records),schema)+"/";
const artifactFacet=old.replace("const ARTIFACT_LEAVES","pub const ARTIFACT_LEAVES")
  .replaceAll('include_str!("'+relative(dirname(artifact),schema)+'/','include_str!("'+prefix);
assert(artifactFacet.includes('include_str!("../../🔣️.json")'));
const model=schema+"/🦀️.rs";
const modelBefore=await readFile(model,"utf8");
assert(!modelBefore.includes("::ARTIFACT_LEAVES"));
const move=before.slice(0,start)+before.slice(end+2);
const edited=move.replace("artifact: ARTIFACT_LEAVES,","artifact: semio_s_artifact_process_process3d_model::ARTIFACT_LEAVES,");
assert(edited.includes("::ARTIFACT_LEAVES,"));
if(Bun.argv.includes("--apply")){
  const record=await readFile(records,"utf8");
  assert(!record.includes("ARTIFACT_LEAVES"));
  const writes=[
    [records,record,record.trimEnd()+"\n\n"+artifactFacet+"\n"],
    [model,modelBefore,modelBefore.trimEnd()+"\n\npub use semio_s_artifact_process_process3d_records::ARTIFACT_LEAVES;\n"],
    [artifact,before,edited],
  ];
  for(const [file,original,next] of writes){assert.equal(await readFile(file,"utf8"),original,file);await writeFile(file,next);}
}
console.log((Bun.argv.includes("--apply")?"Moved":"Verified prospective move of")+" artifact schema facet to Process3D records");
