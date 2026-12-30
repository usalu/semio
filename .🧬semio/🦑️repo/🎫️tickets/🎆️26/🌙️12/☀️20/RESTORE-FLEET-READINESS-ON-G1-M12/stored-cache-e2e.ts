import assert from "node:assert/strict";
import {rm} from "node:fs/promises";
import {resolve,join} from "node:path";
import {startImplementationV1} from "./🗑️generated/stored-trampoline.ts";

const base=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed");
const {fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}=await import(join(base,"🧪️tests/🧫️fixtures/🟦️.ts"));
const {resolveSealedImplementationV1}=await import(join(base,"📤️promotion/🟦️.ts"));
const {readSealedPointerV1,sealedEntryOfV1}=await import(join(base,"🟦️.ts"));
const root=makeFixtureWorkspaceV1("A",join(import.meta.dir,"🗑️generated"));
const entry=sealedEntryOfV1(root,fixtureEntryV1,testPolicyV1);
const environment={...process.env,SEMIO_REPO_SEAL:"sealed"};
for(const k of ["SEMIO_SEALED_PARTITION_PIN","SEMIO_SEALED_PARTITION_ROOT","SEMIO_SEALED_PARTITION_DIGEST","SEMIO_SEALED_DOOR_DIGEST","SEMIO_READY_STAGE"])delete environment[k];
let promotions=0,refreshes=0;
const options={entry:fixtureEntryV1,policy:testPolicyV1,promote:async()=>{promotions++;throw Error("unexpected promotion");},refresh:()=>{refreshes++;return undefined;}};
try{
 await startImplementationV1(root,["repo","cache","status","--json"],environment,options);
 assert.equal(process.exitCode,75);
 assert.equal(promotions,0);
 assert.equal(refreshes,0);
 assert.equal(readSealedPointerV1(entry),undefined);
 process.exitCode=0;
 const prior=await resolveSealedImplementationV1(root,entry,{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy:testPolicyV1});
 assert(prior.pointer?.digest);
 setFixtureTreeV1(root,"B");
 await startImplementationV1(root,["repo","cache","status","--json"],environment,options);
 assert.equal(process.exitCode,0);
 assert.equal(promotions,0);
 assert.equal(refreshes,0);
 assert.equal(readSealedPointerV1(entry)?.digest,prior.pointer.digest);
 console.log(JSON.stringify({coldExit:75,warmExit:0,promotions,refreshes,pointerPreserved:true}));
}finally{await rm(root,{force:true,recursive:true});}
