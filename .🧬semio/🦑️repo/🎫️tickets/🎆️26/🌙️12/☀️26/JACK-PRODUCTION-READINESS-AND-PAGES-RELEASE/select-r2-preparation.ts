import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,readFile,realpath,writeFile} from "node:fs/promises";
import {join,relative} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {awaitCompactLandToolV1,verifyCompactLandToolV1} from "./wait-for-compact-land-tool";
import {runRecordedRepoV1} from "./repo-recorded-child";
import {readR2PreparationStagesV1,verifyR2PreparationSelectionV1} from "./r2-preparation-verifier";
import {requireNoPublishedPreparationV1} from "./r2-preparation-core";
const [option,...extra]=process.argv.slice(2);assert((option==="--check"||option==="--execute")&&extra.length===0);
const root=await realpath(process.cwd()),ticket=await realpath(import.meta.dirname),generated=join(ticket,"🗑️generated"),scoped=relative(root,ticket),oldRun="20261229T150327867Z-74312-shonnq";
assert(scoped&&!scoped.startsWith(".."));const original=["mm","nn","mp","r","ne"],replacement=["mm","nn","mp","r2","ne"];
const argv=(ids:readonly string[])=>["land","batch","--json",...ids.map(id=>join(scoped,"🗑️generated",id))];
const expected=new TextDecoder().decode(Buffer.from(["repo",...argv(original)].join(" ")).subarray(0,200),{stream:true}),dir=join(root,".cache/f/runs",oldRun),sha=(b:Uint8Array)=>createHash("sha256").update(b).digest("hex");
const state=async()=>{const bytes=await readFile(join(dir,"run.json")),row=JSON.parse(bytes.toString());assert.equal(row.id,oldRun);assert.equal(row.command,expected);if(row.state==="running"){assert.equal(row.pid,74312);process.kill(row.pid,0)}else{assert(["finished","failed"].includes(row.state));assert(Number.isSafeInteger(row.finishedAtMs)&&Number.isSafeInteger(row.exitCode))}return {row,bytes}};
const checkBases=async()=>{const stages=await readR2PreparationStagesV1(root),seen=new Set<string>();for(const stage of stages)for(const e of stage.entries){assert(!seen.has(e.path),"Overlapping preparation paths");seen.add(e.path);const file=join(root,e.path),b=await lstat(file).then(async s=>{assert(s.isFile()&&!s.isSymbolicLink(),file);return readFile(file)},(err:any)=>{if(err.code==="ENOENT")return null;throw err});assert.equal(b===null?null:sha(b),e.base,"Base changed: "+e.path)}return stages};
if(option==="--check"){const {row}=await state();console.log(JSON.stringify({oldRun,state:row.state}));process.exit(0)}
const stop=new AbortController(),interrupt=()=>stop.abort(),hold=preparePersistentPhysicalLockV1(join(generated,"jack-r2-preparation.l"));
try{
 assert(hold.tryLock("exclusive"),"Preparation selection already has an owner");process.once("SIGINT",interrupt);process.once("SIGTERM",interrupt);
 while((await state()).row.state==="running"){hold.verify();console.log("Waiting for the exact original preparation batch.");await delay(20000,undefined,{signal:stop.signal})}
 const old=await state(),log=await readFile(join(dir,"output.log"));
 let noPublication=false;try{requireNoPublishedPreparationV1(log.toString());noPublication=true}catch{}
 if(!noPublication){const evidence=await verifyR2PreparationSelectionV1({root,oldRun,selectedRun:oldRun});hold.verify();console.log("[jack-r2-preparation] "+JSON.stringify(evidence))}
 else{
  requireNoPublishedPreparationV1(log.toString());await awaitCompactLandToolV1(root,stop.signal);const stages=await checkBases();assert((await state()).bytes.equals(old.bytes));assert((await readFile(join(dir,"output.log"))).equals(log));hold.verify();
  await writeFile(join(generated,"jack-r2-preparation-owner.json"),JSON.stringify({version:1,oldRun,oldRecordSha256:sha(old.bytes),oldLogSha256:sha(log),stageIds:replacement})+"\n",{flag:"wx",mode:0o600});
  assert.deepEqual(await checkBases(),stages);assert((await state()).bytes.equals(old.bytes));assert((await readFile(join(dir,"output.log"))).equals(log));await verifyCompactLandToolV1(root);hold.verify();
  const child=await runRecordedRepoV1(root,["land","batch","--json","--no-rebase",...replacement.map(id=>join(scoped,"🗑️generated",id))],stop.signal);
  const evidence=await verifyR2PreparationSelectionV1({root,oldRun,selectedRun:child.record.id});hold.verify();console.log("[jack-r2-preparation] "+JSON.stringify(evidence));
 }
}finally{process.removeListener("SIGINT",interrupt);process.removeListener("SIGTERM",interrupt);hold.close()}
