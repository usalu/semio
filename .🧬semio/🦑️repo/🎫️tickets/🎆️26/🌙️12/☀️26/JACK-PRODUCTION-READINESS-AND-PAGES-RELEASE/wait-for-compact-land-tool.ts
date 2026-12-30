import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,realpath} from "node:fs/promises";
import {join,relative,resolve} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {readCompletedRepoRunV1,runRecordedRepoV1} from "./repo-recorded-child";

const owner="20261229T172435456Z-32364-clzm7z",ownerStage=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️26/JACK-PRODUCTION-READINESS-AND-PAGES-RELEASE/🗑️generated/pv1",ownerManifest="4359f42e7d1fb72879f1aa6dd035612d96dffb664f5d4675baa92c822aceebe0",base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/";
const pins=[
 [base+"🧬️schema/🔣️.json","3e03c29238ca4c8060a8e228b6dc2fb097ca40b0548579d777b9356ad6e6dd3e"],
 [base+"🟦️.ts","399da891604f7bde2e8e8695ffe938b25fe7bacadd6e85e4097d3416b0bf5b41"],
 [base+"🧪️tests/🟦️.ts","a63e18f223e57443fa5d8d63d08d9c8e595f10ada72a78acfb71db24c16fabb5"],
 [base+"🧪️tests/compact-stage.json","a5d9d8de7ba3293f8c51147acbf6b72534661b3d37a1725dde0855c0d189bca6"],
] as const;
const entries=[
 ["421345dbf2f90e64","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/⚙️runtime/🟦️.ts"],
 ["5053d919b113e4e1","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🧰️utility/🟦️.ts"],
] as const;
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex"),hex=/^[a-f0-9]{64}$/u;
class SealedStale extends Error {}
const manifestPath=(root:string)=>join(root,ownerStage,"stage.json");
async function ownerState(root:string){
 const path=join(root,".cache/f/runs",owner,"run.json"),record=JSON.parse(await readFile(path,"utf8"));
 assert.equal(record.version,1);assert.equal(record.id,owner);assert.equal(record.pid,32364);
 const expected=new TextDecoder().decode(Buffer.from(["repo","land",ownerStage].join(" ")).subarray(0,200),{stream:true});assert.equal(record.command,expected);
 assert(Number.isSafeInteger(record.startedAtMs)&&record.startedAtMs>0);
 if(record.state==="running"){assert.equal(record.exitCode,undefined);process.kill(record.pid,0);return "running" as const}
 assert.equal(record.state,"finished");assert.equal(record.exitCode,0);assert(Number.isSafeInteger(record.finishedAtMs)&&record.finishedAtMs>=record.startedAtMs);
 const done=await readCompletedRepoRunV1(root,owner,["land",ownerStage]);
 assert(!done.log.includes("[output log full:"),"Owner output is truncated");
 assert(/(?:Landed 4 file\(s\) in area\(s\)[^\r\n]*rollback point pv1-|4 Datei\(en\) in Bereich\(en\)[^\r\n]*gelandet; Rücksetzpunkt pv1-)/u.test(done.log),"Missing committed pv1 landing verdict");
 return "finished" as const;
}
async function livePins(root:string){
 assert.equal(hash(await readFile(manifestPath(root))),ownerManifest,"Owner stage manifest changed");
 for(const [path,sha] of pins)assert.equal(hash(await readFile(join(root,path))),sha,"Owner live source differs: "+path);
}
async function sealedPins(root:string){
 const store=join(root,".🧬semio/🦑️repo/⚡️cache/implementation"),held=[] as {id:string;digest:string;pointer:Buffer}[];
 for(const [id,entry] of entries){
  const dir=join(store,id),pointer=await readFile(join(dir,"current.json")),p=JSON.parse(pointer.toString("utf8"));
  assert.equal(p.version,1);assert.equal(p.entry,entry);assert(typeof p.digest==="string"&&hex.test(p.digest));
  const bytes=await readFile(join(dir,p.digest+".json"));assert.equal(hash(bytes),p.digest,"Sealed manifest digest changed");
  const m=JSON.parse(bytes.toString("utf8"));assert.equal(m.version,1);assert.equal(m.entry,entry);assert.equal(await realpath(m.root),root);assert(Array.isArray(m.files));
  for(const [path,sha] of pins.slice(0,2)){const rows=m.files.filter((row:{path?:string})=>row.path===path);assert.equal(rows.length,1,"Sealed owner missing or duplicated: "+path);if(rows[0].sha256!==sha)throw new SealedStale("Sealed owner differs: "+path);assert.equal(hash(await readFile(join(store,"contents",sha.slice(0,2),sha))),sha,"Sealed content differs: "+path)}
  held.push({id,digest:p.digest,pointer});
 }
 for(const row of held)assert.deepEqual(await readFile(join(store,row.id,"current.json")),row.pointer,"Sealed pointer changed during verification");
 return held.map(({id,digest})=>({id,digest}));
}

/** 🔏️ Requires the exact committed owner, live postimages and active sealed runtime and utility closures. */
export async function verifyCompactLandToolV1(workspace:string){
 const root=await realpath(resolve(workspace));assert.equal(await ownerState(root),"finished");await livePins(root);const sealed=await sealedPins(root);await livePins(root);assert.equal(await ownerState(root),"finished");return Object.freeze({owner,sealed});
}

/** ⏳ Waits for the exact owner and reconciles stale sealed tools under the shared lock. */
export async function awaitCompactLandToolV1(workspace:string,signal:AbortSignal){
 const root=await realpath(resolve(workspace));
 for(;;){
  signal.throwIfAborted();
  if(await ownerState(root)==="running"){
   console.log("Waiting for the exact pv1 landing.");
   await delay(20000,undefined,{signal});
   continue;
  }
  try{return {...await verifyCompactLandToolV1(root),promoted:false}}catch(error){if(!(error instanceof SealedStale))throw error}
  const hold=preparePersistentPhysicalLockV1(join(import.meta.dirname,"🗑️generated","compact-land-tool.l"));
  try{
   if(hold.tryLock("exclusive")){
    hold.verify();
    try{return {...await verifyCompactLandToolV1(root),promoted:false}}catch(error){if(!(error instanceof SealedStale))throw error}
    console.log("The committed compact owner is not yet in both sealed closures; promoting once.");
    await livePins(root);hold.verify();
    await runRecordedRepoV1(root,["land","change","status"],signal,{SEMIO_REPO_SEAL:"promote"});
    hold.verify();
    return {...await verifyCompactLandToolV1(root),promoted:true};
   }
  }finally{hold.close()}
  await delay(20000,undefined,{signal});
 }
}

async function main(){
 const [mode,...extra]=process.argv.slice(2);assert((mode==="--check"||mode==="--execute")&&extra.length===0,"Use --check or --execute");const root=await realpath(process.cwd());assert.equal(await realpath(resolve(import.meta.dirname,"../../../../../../..")),root);
 if(mode==="--check"){const state=await ownerState(root);if(state==="running"){console.log(JSON.stringify({owner,state}));return}console.log(JSON.stringify(await verifyCompactLandToolV1(root)));return}
 const controller=new AbortController(),abort=()=>controller.abort();process.once("SIGINT",abort);process.once("SIGTERM",abort);
 try{console.log(JSON.stringify(await awaitCompactLandToolV1(root,controller.signal)))}
 finally{process.removeListener("SIGINT",abort);process.removeListener("SIGTERM",abort)}
}
if(import.meta.main)await main();
