import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,lstat,realpath} from "node:fs/promises";
import {join,relative,resolve} from "node:path";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {runRecordedRepoV1} from "./repo-recorded-child";
import {verifyCompactLandToolV1} from "./wait-for-compact-land-tool";

const root=await realpath(process.cwd()),ticket=import.meta.dirname,generated=join(ticket,"🗑️generated"),stage=join(generated,"q2"),stagePin="8ad1b169eb6c6a276fc6ea444fffdf2b6890d08665e73e41eb81a4d6d451cd0a",acceptance="20261229T170423700Z-90129-j3nvja",pv1="20261229T172435456Z-32364-clzm7z",producer="20261229T152622502Z-37121-ayzr2c";
const h=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex"),expectedCommand=(parts:string[])=>new TextDecoder().decode(Buffer.from(parts.join(" ")).subarray(0,200),{stream:true});
const acceptCommand=expectedCommand(["repo","tools","exec","--light","bun","--",relative(root,join(ticket,"flow-release-acceptance.ts")),producer]);
const ownerCommand=expectedCommand(["repo","land",relative(root,join(generated,"pv1"))]);
assert.equal(await realpath(resolve(ticket,"../../../../../../..")),root);

async function record(id:string,command:string){const value=JSON.parse(await readFile(join(root,".cache/f/runs",id,"run.json"),"utf8"));assert.equal(value.version,1);assert.equal(value.id,id);assert.equal(value.command,command);assert(Number.isSafeInteger(value.startedAtMs)&&value.startedAtMs>0);if(value.state==="running"){assert.equal(value.exitCode,undefined);return {id,state:"running" as const}}assert(["finished","failed","cancelled"].includes(value.state));assert(Number.isSafeInteger(value.exitCode));assert(Number.isSafeInteger(value.finishedAtMs)&&value.finishedAtMs>=value.startedAtMs);return {id,state:value.state as string,exitCode:value.exitCode as number,finishedAtMs:value.finishedAtMs as number};}

async function stageState(){
 const bytes=await readFile(join(stage,"stage.json"));assert.equal(h(bytes),stagePin);const value=JSON.parse(bytes.toString()) as {version:number;id:string;bases:Record<string,string|null>;blobs:Record<string,string>;deletes:string[]};assert.equal(value.version,1);assert.equal(value.id,"q2");assert.equal(Object.keys(value.bases).length,10);assert.deepEqual(value.deletes,[]);assert.deepEqual(Object.keys(value.bases).sort(),Object.keys(value.blobs).sort());
 const drift:string[]=[];for(const [path,base] of Object.entries(value.bases)){const blob=value.blobs[path]!;assert.match(blob,/^[a-f0-9]{64}$/);assert.equal(h(await readFile(join(stage,"blob",blob))),blob,path);let current:string|null;try{const file=join(root,path);assert((await lstat(file)).isFile());current=h(await readFile(file))}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;current=null}if(current!==base)drift.push(path);if(base!==null)assert.equal(h(await readFile(join(stage,"base",base))),base,path)}
 return {stage:"q2",stageSha256:stagePin,writes:10,drift};
}

const [mode,...extra]=process.argv.slice(2);assert(["--inspect","--check-compact","--check","--execute"].includes(mode??"")&&extra.length===0,"Use --inspect, --check-compact, --check, or --execute");
const inspect=async()=>({acceptance:await record(acceptance,acceptCommand),compactOwner:await record(pv1,ownerCommand),candidate:await stageState()});
const ready=async()=>{const before=await inspect();assert.notEqual(before.acceptance.state,"running","Original Flow acceptance remains active");assert.notEqual(before.compactOwner.state,"running","Compact owner remains active");assert.deepEqual(before.candidate.drift,[],"Flow stage bases changed");const tool=await verifyCompactLandToolV1(root);assert.deepEqual((await inspect()).candidate,before.candidate);assert.notEqual((await record(acceptance,acceptCommand)).state,"running");return {before,tool}};
if(mode==="--inspect")console.log(JSON.stringify(await inspect()));
else if(mode==="--check-compact")console.log(JSON.stringify(await verifyCompactLandToolV1(root)));
else if(mode==="--check")console.log(JSON.stringify(await ready()));
else{
 const hold=preparePersistentPhysicalLockV1(join(generated,"flow-q2-gate.l")),stop=new AbortController(),cancel=()=>stop.abort();
 try{assert(hold.tryLock("exclusive"),"Flow compact check already owned");process.once("SIGINT",cancel);process.once("SIGTERM",cancel);hold.verify();await ready();hold.verify();const run=await runRecordedRepoV1(root,["land","check",relative(root,stage)],stop.signal);hold.verify();await ready();console.log("FLOW_Q2_CHECK "+JSON.stringify({stageSha256:stagePin,run:run.record.id,exitCode:run.record.exitCode}));}
 finally{process.removeListener("SIGINT",cancel);process.removeListener("SIGTERM",cancel);hold.close()}
}
