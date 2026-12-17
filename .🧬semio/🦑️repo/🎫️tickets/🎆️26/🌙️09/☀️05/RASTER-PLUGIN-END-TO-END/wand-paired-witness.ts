import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile, readdir } from "node:fs/promises";
import { basename, isAbsolute, join, resolve } from "node:path";

const selection="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎯️select-pixels";
const owners=[selection+"/🦀️.rs",selection+"/📦️coverage/🦀️.rs","🧰️framework/🔨️modules/🔲️pixels/✍️editing/🦀️.rs"];
async function hash(path:string){const h=createHash("sha256");for await(const chunk of createReadStream(path))h.update(chunk);return h.digest("hex");}

/** 🪪️ Checks indexed guest source owners and hashes each browser artifact without claiming an unverified transpilation link. */
export async function witnessWandCandidate(capturePath:string,packageDir:string){
 const capture=JSON.parse(await readFile(resolve(capturePath),"utf8")); assert.equal(capture.exit?.status,0,"Guest capture must be complete");
 const receiptBytes=await readFile(resolve(capture.receipt.path));assert.equal(createHash("sha256").update(receiptBytes).digest("hex"),capture.receipt.sha256,"Guest receipt digest mismatch");
 const receipt=JSON.parse(receiptBytes.toString("utf8")),inputs=new Map((receipt.inputs??[]).filter((row:any[])=>row[1]==="file").map((row:any[])=>[receipt.strings[row[0]],row[2]]));
 const sources=[];for(const path of owners){const absolute=resolve(path),observed=await hash(absolute),indexed=inputs.get(absolute);assert.equal(indexed,observed,"Guest source owner differs from its capture: "+path);sources.push({path,sha256:observed});}
 const candidates=[...new Set((receipt.strings??[]).filter((s:unknown):s is string=>typeof s==="string"&&isAbsolute(s)&&basename(s)==="semio_hub_raster_component.wasm"))];assert.equal(candidates.length,1,"One compiler artifact required");
 const witnesses=(receipt.units??[]).flatMap((unit:any)=>unit.artifacts??[]).filter((entry:any)=>receipt.strings?.[entry.path]===candidates[0]);
 assert.equal(witnesses.length,1,"One compiler artifact digest required");
 const retainedSha256=await hash(candidates[0]!).catch(()=>null);
 const compiler={path:candidates[0],receiptSha256:witnesses[0].sha256,retainedSha256,retainedMatchesReceipt:retainedSha256===witnesses[0].sha256};
 const names=(await readdir(packageDir)).filter(name=>/^semio_hub_raster_component(?:\.js|\.core\d*\.wasm)$/.test(name)).sort();
 assert(names.includes("semio_hub_raster_component.js")&&names.some(name=>name.endsWith(".wasm")),"Browser guest package is incomplete");
 const files=[];for(const name of names)files.push({name,sha256:await hash(join(packageDir,name))});
 return {capture:resolve(capturePath),receiptSha256:capture.receipt.sha256,compiler,sources,packageDir:resolve(packageDir),browserFiles:files,transpilationLink:"not-independently-verified", archivalNote:"Compiler output may have been replaced after the recorded packaging; browser bytes are independently hashed."};
}
