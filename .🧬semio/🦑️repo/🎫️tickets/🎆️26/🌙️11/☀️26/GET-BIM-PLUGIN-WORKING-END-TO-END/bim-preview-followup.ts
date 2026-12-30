import assert from "node:assert/strict";
import { existsSync,mkdtempSync,readFileSync,renameSync,rmSync,writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { compileJsonSchemaSubset } from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { withExistingCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { landChangesetV1,landStageReceiptV1,landStageWriteV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import { landLiveBytesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/📖️live-read/🟦️.ts";
import schema from "./bim-preview-followup.schema.json";

const browserBundleRoot="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle";
export const packedPreviewRoot=browserBundleRoot+"/📦️distribution/🗜️packed";
export const packedPreviewShardCaller=browserBundleRoot+"/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts";
type Change=Readonly<{path:string;before:string|null;after:string}>;
const browserExportRoot="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev";
const compilerPaths=new Set(["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts","🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️compiler-proof.ts","🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🧾️bim-evidence/🟦️.ts","🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🧾️bim-evidence/🧬️schema/🔣️.json"]);
const groups={
  "semio.bim.packed-preview-followup/v1":{
    id:"preview",title:"Complete scoped packed BIM preview loading",
    includes:(path:string)=>path.startsWith(packedPreviewRoot+"/")||path===packedPreviewShardCaller,
  },
  "semio.bim.raw-export-followup/v1":{
    id:"export",title:"Export the held BIM browser product",
    includes:(path:string)=>path.startsWith(browserExportRoot+"/🌐️browser-pack/")||path.startsWith(browserExportRoot+"/🌱️birth/🌐️browser/"),
  },
  "semio.bim.compiler-capture-followup/v1":{
    id:"compiler",title:"Capture the issued BIM release compiler evidence",
    includes:(path:string)=>compilerPaths.has(path),
  },
} as const;
type Group=keyof typeof groups;

const validator=compileJsonSchemaSubset(schema);
const generated=fileURLToPath(new URL("./🗑️generated/",import.meta.url));
const sha=(bytes:Uint8Array)=>Bun.SHA256.hash(bytes,"hex");
const digest=/^[a-f0-9]{64}$/u;

/** 📋 Verifies the reviewed file identities and the declared BIM follow-up scope. */
export function parseBimSourceFollowupV1(value:unknown){
  assert.deepEqual(validator.validate(value),[],"Invalid packed preview follow-up review");
  const {schema:group,changes}=value as {schema:Group;changes:Change[]};
  const policy=groups[group];
  const paths=new Set<string>();
  for(const {path,before,after} of changes){
    assert.ok(policy.includes(path)&&!path.includes("\\")&&!path.includes("\0")&&
      path.split("/").every(part=>part&&part!==".."&&part!==".")&&!paths.has(path)&&before!==after,
      "Packed preview review path or preimage is invalid "+path);
    paths.add(path);
  }
  if(policy.id==="compiler")assert.equal(paths.size,compilerPaths.size,"Compiler evidence requires the complete reviewed source group");
  return {id:policy.id,title:policy.title,changes};
}

function readBase(root:string,path:string):string|null{
  try {return sha(landLiveBytesV1(join(root,path)));} catch(error) {
    if((error as NodeJS.ErrnoException).code==="ENOENT")return null;
    throw error;
  }
}

async function main(){
  const [anchorFile,anchorPin,reviewFile,reviewPin,extra]=process.argv.slice(2);
  assert.ok(!extra&&anchorFile&&reviewFile&&digest.test(anchorPin??"")&&digest.test(reviewPin??""),
    "Provide the frozen source receipt and its hash, followed by the packed review and its hash");
  const receipt=readFileSync(anchorFile!),review=readFileSync(reviewFile!);
  assert.equal(sha(receipt),anchorPin,"Frozen packed source receipt changed");
  assert.equal(sha(review),reviewPin,"Packed preview review changed");
  const anchor=JSON.parse(receipt.toString("utf8"));
  assert.ok(anchor?.schema==="semio.bim.frozen-lock-input/v1"&&anchor.stage==="am"&&digest.test(anchor.planPin??"")&&digest.test(anchor.sourceCut??""));
  const plan=readFileSync(join(generated,"overlay-batch-plan.json"));
  assert.equal(sha(plan),anchor.planPin,"Audited source plan changed");
  const staged=new Set<string>(JSON.parse(plan.toString("utf8")).stages.flatMap((rows:{path:string}[])=>rows.map(row=>row.path)));
  const {id,title,changes}=parseBimSourceFollowupV1(JSON.parse(review.toString("utf8")));
  const controller=new AbortController(),{signal}=controller;
  const cancel=()=>controller.abort(new Error("Packed preview staging cancelled"));
  process.once("SIGINT",cancel);
  process.once("SIGTERM",cancel);
  try {
    await withExistingCheckoutSnapshotV1(process.cwd(),anchor.snapshot,signal,async held=>{
      assert.equal(held.digest,anchor.sourceCut,"Frozen packed source cut changed");
      const directory=join(generated,id);
      assert.ok(!existsSync(directory),"BIM source follow-up already exists");
      const temporary=mkdtempSync(join(generated,id+"-"));
      try {
        writeFileSync(join(temporary,"stage.json"),JSON.stringify({
          version:1,id,lane:"agent",title,bases:{},objects:{},deletes:[],
        }),{flag:"wx"});
        for(const row of changes){
          signal.throwIfAborted();
          assert.ok(!staged.has(row.path),"Packed preview review overlaps the frozen source closure");
          assert.equal(readBase(held.root,row.path),row.before,"Packed preview frozen preimage changed "+row.path);
          const bytes=landLiveBytesV1(join(process.cwd(),row.path));
          assert.equal(sha(bytes),row.after,"Packed preview reviewed postimage changed "+row.path);
          landStageWriteV1(held.root,temporary,row.path,bytes,held.root);
        }
        const stage=landChangesetV1(temporary);
        const exact=new Map(changes.map(row=>[row.path,row]));
        assert.equal(stage.entries.length,exact.size);
        for(const entry of stage.entries){
          const expected=exact.get(entry.path);
          assert.deepEqual([entry.base,entry.after],[expected?.before,expected?.after],"Packed preview stage differs from the review");
        }
        renameSync(temporary,directory);
        console.log(JSON.stringify({directory,reviewPin,receipt:landStageReceiptV1(stage),stagePin:sha(readFileSync(join(directory,"stage.json"))),entries:stage.entries.length}));
      } finally {rmSync(temporary,{recursive:true,force:true});}
    });
  } finally {
    process.off("SIGINT",cancel);
    process.off("SIGTERM",cancel);
  }
}

if(import.meta.main)await main();
