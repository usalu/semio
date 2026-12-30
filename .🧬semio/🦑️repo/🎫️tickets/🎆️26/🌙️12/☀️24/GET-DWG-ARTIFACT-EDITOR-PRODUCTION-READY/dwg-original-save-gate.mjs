
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {blake3} from "@noble/hashes/blake3.js";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const ticket=".\u{1f9ec}semio/\u{1f991}\uFE0Frepo/\u{1f3ab}\uFE0Ftickets/\u{1f386}\uFE0F26/\u{1f319}\uFE0F12/\u2600\uFE0F24/GET-DWG-ARTIFACT-EDITOR-PRODUCTION-READY";
const root="\u{1f9f0}\uFE0Fframework/\u{1f6cd}\uFE0Fproducts/\u{1f4bb}\uFE0Fos/\u{1f528}\uFE0Fmodules/\u{1f4fa}\uFE0Frenderer/\u{1f9d1}\u200D\u{1f3a8}engine/\u{1f9f1}\uFE0Felements/\u{1f3db}\uFE0FShellHost/\u{1f4e4}\uFE0Fdocument-transfer-tabs";
const fixture=await Bun.file(ticket+"/dwg-original-save-contract.json").json();
const {stageOriginalNaturalFileV1,holdOriginalNaturalFileV1,findOriginalNaturalFileV1}=await import(pathToFileURL(resolve(root,"\u{1f4e5}\uFE0Foriginal-natural-file/\u{1f7e6}\uFE0F.ts")).href);
const signal=new AbortController().signal, owner={}, other={};
const original=Uint8Array.from(fixture.source);
const source=await stageOriginalNaturalFileV1(new Blob([original]),signal,()=>{});
holdOriginalNaturalFileV1(owner,fixture.format,source,Uint8Array.from(fixture.archive));
for(const row of fixture.cases){
 const result=await findOriginalNaturalFileV1(row.sameOwner?owner:other,row.format,Uint8Array.from(row.archive),signal);
 assert.equal(result!==null,row.original,row.id);
 if(result){const bytes=new Uint8Array(await result.arrayBuffer());assert.deepEqual(bytes,original);assert.equal(Buffer.from(blake3(bytes)).toString("hex"),Buffer.from(blake3(original)).toString("hex"));}
}
assert.notEqual(createHash("sha256").update(Uint8Array.from(fixture.archive)).digest("hex"),createHash("sha256").update(Uint8Array.from(fixture.cases[1].archive)).digest("hex"));
console.log("neutral owner/format/archive checks: 4/4; independent BLAKE3 and SHA-256 checks passed");
const live=await Bun.file(root+"/\u{1f536}\uFE0Fscope/\u{1f7e6}\uFE0F.tsx").text();
assert.ok(live.includes("holdOriginalNaturalFileV1("),"RED: production open never binds original bytes");
assert.ok(live.includes("findOriginalNaturalFileV1("),"RED: production save never selects unchanged original");
