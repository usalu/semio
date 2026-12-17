import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
const root=import.meta.dir, generated=join(root,"🗑️generated"), guest=join(generated,"raster-guest-continuation-web");
const verified=join(generated,"raster-continuation-source-verified.json"), output=join(root,"../../../../../../../.cache/f/runs/20261213T060218526Z-87812-7vatlo/output.log");
const base="semio_hub_raster_component", files=[".js",".core.wasm",".core2.wasm",".core3.wasm"].map(s=>base+s);
const hash=async(path:string)=>{const h=createHash("sha256");for await(const chunk of createReadStream(path))h.update(chunk);return h.digest("hex");};
console.log("[CAP WAIT] Waiting for source receipt and complete browser factory");
const capturePath=join(generated,"raster-guest-continuation-verified.json"), expectedPath=join(generated,"raster-continuation-expected-inputs.json");
const workspace=resolve(root,"../../../../../../..");
let validated=false;
for(;;){
 if(!validated && await Bun.file(capturePath).exists()){
  let capture:any;try {capture=await Bun.file(capturePath).json();} catch {await Bun.sleep(1000);continue;}
  assert.equal(capture.exit?.status,0,"Candidate Cargo capture must succeed");
  const receiptPath=resolve(capture.receipt.path); assert.equal(await hash(receiptPath),capture.receipt.sha256,"Cargo receipt digest mismatch");
  const receipt=await Bun.file(receiptPath).json(); const expected=await Bun.file(expectedPath).json() as Array<{path:string;sha256:string}>; assert(expected.length>=8,"Expected source list must not be empty or truncated");
  for(const entry of expected){ const wanted=resolve(workspace,entry.path); const matches=(receipt.inputs as Array<[number,string,string]>).filter(row=>row[1]==="file" && resolve(receipt.strings[row[0]])===wanted); assert(matches.length>0,`Receipt missing ${entry.path}`); assert(matches.every(row=>row[2]===entry.sha256),`Receipt source mismatch ${entry.path}`); }
  await writeFile(verified,JSON.stringify({capture:capturePath,receipt:receiptPath,receiptSha256:capture.receipt.sha256,expectedInputsSha256:await hash(expectedPath),verified:expected.length},null,2)); validated=true; console.log("[CAP WAIT] Verified Cargo receipt and expected source digests");
 }

 const proof=Bun.file(verified), log=Bun.file(output);
 if(validated && await proof.exists() && await log.exists()){
  const text=await log.text(); const ready=text.includes("Prepared verified continuation browser factory")||text.includes("Prepared private Raster browser factory");
  if(ready && (await Promise.all(files.map(name=>Bun.file(join(guest,name)).exists()))).every(Boolean)) break;
 }
 await Bun.sleep(2000);
}
const proof=JSON.parse(await Bun.file(verified).text()); assert(proof && typeof proof==="object");
const receipt:Record<string,string>={};for(const name of files)receipt[name]=await hash(join(guest,name));
const frontend=join(root,"../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🟦️.tsx");
const sourceSha=await hash(frontend);const receiptPath=join(generated,"raster-cap-candidate-digests.json");await writeFile(receiptPath,JSON.stringify(receipt,null,2));
console.log("[CAP READY]",JSON.stringify({receiptPath,sourceSha,receipt}));
