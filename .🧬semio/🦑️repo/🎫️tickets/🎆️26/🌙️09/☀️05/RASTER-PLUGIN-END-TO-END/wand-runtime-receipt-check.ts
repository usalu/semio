import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { basename, isAbsolute, resolve } from "node:path";
const manifestPath=resolve(import.meta.dir,"🗑️generated/wand-runtime-promotion-manifest.json");
const manifest=JSON.parse(await readFile(manifestPath,"utf8"));
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
for(const key of ["base","selection","helper"]){assert.equal(hash(Buffer.from(manifest[key].bytes,"base64")),manifest[key].sha256,`manifest ${key} corrupted`);}
assert.equal(hash(await readFile(resolve(manifest.patch.path))),manifest.patch.sha256,"patch changed");
const [mode,capturePath]=process.argv.slice(2);
if(mode==="preflight"){
 assert.equal(hash(await readFile(resolve(manifest.base.path))),manifest.base.sha256,"selection changed since preparation");
 assert.equal(await Bun.file(resolve(manifest.helper.path)).exists(),false,"helper already exists");
 console.log(JSON.stringify({mode,base:manifest.base.sha256,selection:manifest.selection.sha256,helper:manifest.helper.sha256,patch:manifest.patch.sha256}));
}else if(mode==="receipt"){
 assert(capturePath,"receipt mode requires a completed held cargo capture");
 for(const key of ["selection","helper"]) assert.equal(hash(await readFile(resolve(manifest[key].path))),manifest[key].sha256,`live ${key} changed`);
 const capture=JSON.parse(await readFile(resolve(capturePath),"utf8"));assert.equal(capture.exit?.status,0,"compiler failed");
 const raw=await readFile(resolve(capture.receipt.path));assert.equal(hash(raw),capture.receipt.sha256,"receipt digest mismatch");
 const receipt=JSON.parse(raw.toString("utf8")),inputs=new Map((receipt.inputs??[]).filter((row:any[])=>row[1]==="file").map((row:any[])=>[receipt.strings[row[0]],row[2]]));
 for(const key of ["selection","helper"]) assert.equal(inputs.get(resolve(manifest[key].path)),manifest[key].sha256,`receipt lacks exact ${key} input`);
 const rows=(receipt.units??[]).flatMap((u:any)=>u.artifacts??[]).filter((r:any)=>{let p=receipt.strings[r.path];return typeof p==="string"&&isAbsolute(p)&&basename(p)==="semio_hub_raster_component.wasm"});
 assert.equal(rows.length,1,"one component artifact required");let artifact=resolve(receipt.strings[rows[0].path]);assert.equal(hash(await readFile(artifact)),rows[0].sha256,"held component bytes differ from receipt");
 console.log(JSON.stringify({mode,receipt:capture.receipt.sha256,artifact,artifactSha256:rows[0].sha256,selection:manifest.selection.sha256,helper:manifest.helper.sha256}));
}else throw new Error("usage: wand-runtime-receipt-check.ts preflight | receipt CAPTURE");
