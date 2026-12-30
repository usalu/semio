import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {join} from "node:path";

const root=process.cwd(),generated=join(import.meta.dirname,"🗑️generated"),paths=["🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🕸️wasm/🔣️policy/🟦️.ts"],accepted=["mu","mf"],base=["ae28663368421ceb251fe39b54c5d0cebc1c569e590c3743ef1fa896f390b816","ce5aaf07bd0df76b07528c7b92430b84961a7517211696db582790e31f22a636"],live=["e0771832617294f658c6162297eeea580003f2614e6b4dd3d19004ba2369154f","d97835b9c09040a0bce21db310e00767864d86fecb14b992856f6cd8a4a36f77"],post=["a56f85328871a14f33fb8c54209195b5f24da35ba05106a9f6a3176ee50d86b2","b82e78c298f07b4272f448167a6d66067c366462e7ff48ebb3a0d830b72318dd"];
const digest=(s:string)=>createHash("sha256").update(s).digest("hex"),replace=(text:string,before:string,after:string)=>{assert.equal(text.split(before).length,2,"Expected one exact replacement");return text.replace(before,after)};
const oldImport="use semio_framework_job_context_ledger::{StepLedger,ParkedState,TurnFloor,TurnReserve,OriginalBirthBaseline,NativeReadinessInterruption,NativeReadinessWitness,SourceTurnReference,JobPayloadLedgerReference,StepCancelReference};",newImport="use semio_framework_job_context_ledger::{StepLedger,ParkedState,TurnFloor,TurnReserve,OriginalBirthBaseline,SourceTurnReference,JobPayloadLedgerReference,StepCancelReference};\npub use semio_framework_job_context_ledger::{NativeReadinessInterruption,NativeReadinessWitness};",oldCall="recordPublishedWasmV1(value.workspace,request.path,value.environment)",newCall="recordPublishedWasmV1(value.invocation.capabilities,value.workspace,request.path,value.environment)";
const transformations=[[oldImport,newImport],[oldCall,newCall]] as const,manifest=JSON.parse(await readFile(join(generated,"np/stage.json"),"utf8"));
assert.equal(manifest.id,"np");assert.deepEqual(Object.keys(manifest.bases).sort(),[...paths].sort());
for(let i=0;i<paths.length;i++){
 const path=paths[i]!,[before,after]=transformations[i]!,original=await readFile(join(generated,accepted[i]!,"base",base[i]!),"utf8"),peer=await readFile(join(root,path),"utf8"),approved=await readFile(join(generated,accepted[i]!,"tree",path),"utf8"),target=join(generated,"np/tree",path);
 assert.equal(digest(original),base[i]);assert.equal(digest(peer),live[i]);assert.equal(digest(approved),post[i]);assert.equal(manifest.bases[path],live[i]);
 assert.equal(replace(original,before,after),peer,"Peer delta differs from the observed exact change");
 const merged=replace(approved,before,after);assert.equal(replace(merged,after,before),approved,"Approved change was not retained");
 if(process.argv[2]==="--write")await writeFile(target,merged);else assert.equal(await readFile(target,"utf8"),merged,"Staged merge differs");
 console.log(JSON.stringify({path,base:base[i],peer:live[i],approved:post[i],merged:digest(merged)}));
}
