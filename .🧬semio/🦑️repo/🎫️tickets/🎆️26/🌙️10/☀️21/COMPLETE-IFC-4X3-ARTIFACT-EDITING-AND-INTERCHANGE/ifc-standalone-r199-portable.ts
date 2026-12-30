import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,relative,sep} from "node:path";
import {sourceFile} from "./ifc-scalar-source-overlay.ts";
import {sourceWithoutSnapshotCopy} from "./ifc-scalar-export-without-copy.ts";

const digest=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const updates=new Map<string,string>();
const sources=[[sourceFile,"afdd1eba60b5ed10d3df00cfd391df90b7db478cbafb683903f01e484aa767b9","bdb60bac709424117eb2769fd7969474cafb8ebddf8f822e32ee79413aa51006",sourceWithoutSnapshotCopy]] as const;
export const plan=sources.map(([path,before,after,transform])=>{
  const original=readFileSync(path,"utf8");
  assert.equal(digest(original),before,path);
  const updated=transform(original);
  assert.equal(digest(updated),after,path);
  updates.set(path,updated);
  return {file:relative(process.cwd(),path).split(sep).join("/"),before,after,bytes:Buffer.byteLength(updated)};
});
if(import.meta.main) {
  const receipt=JSON.stringify({version:1,scope:"ifc-standalone-scalar-export-proof",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,receipt);
  console.log(digest(receipt));
}
