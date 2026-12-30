import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,readFile,readdir} from "node:fs/promises";
import {join,relative} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {releaseRunId} from "./release-run-cut";
import {machineStateDirectoryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";

const [runId,mode,...extra]=process.argv.slice(2);
assert(runId&&releaseRunId.test(runId)&&(mode===undefined||mode==="--inspect")&&extra.length===0);
const root=process.cwd(),ticket=import.meta.dirname,generated=join(ticket,"🗑️generated"),stage=join(generated,"lz");
const recordPath=join(root,".cache/f/runs",runId,"run.json");
const logPath=join(root,".cache/f/runs",runId,"output.log");
const command=["repo tools exec --cwd",root,"cargo -- metadata --locked --format-version 1 --manifest-path ✏️s/Cargo.toml"].join(" ");
const expected=new TextDecoder().decode(Buffer.from(command).subarray(0,200),{stream:true});
const digest=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
async function state() {
 const record=JSON.parse(await readFile(recordPath,"utf8"));
 assert.equal(record.id,runId);
 assert.equal(record.command,expected);
 if(record.state==="running"){
  assert(Number.isSafeInteger(record.pid)&&record.pid>0);
  process.kill(record.pid,0);
 } else if(record.state==="failed"){
  assert.equal(record.exitCode,101);
  assert.match(await readFile(logPath,"utf8"),/cannot update the lock file [^\r\n]+because --locked was passed/u);
 } else {
  assert.equal(record.state,"finished");
  assert.equal(record.exitCode,0);
 }
 return record.state;
}
async function registryReady() {
 const index=join(machineStateDirectoryV1()??join(root,".cache"),"b","r","m","cargo","home","registry","index");
 const registries=await readdir(index,{withFileTypes:true}).catch(error=>{
  if(error.code==="ENOENT")return [];
  throw error;
 });
 for(const registry of registries.filter(entry=>entry.isDirectory())){
  const entry=await lstat(join(index,registry.name,".cache","re","sv","resvg")).catch(error=>{
   if(error.code==="ENOENT")return undefined;
   throw error;
  });
  if(entry?.isFile()&&entry.size>0)return true;
 }
 return false;
}
async function verifyStage() {
 const bytes=await readFile(join(stage,"stage.json"));
 assert.equal(digest(bytes),"415ad0b87ed832259f5fabee7e8760968be9901b74138fbe34689aa5a0676127");
 const {bases}=JSON.parse(bytes.toString()) as {bases:Record<string,string>};
 for(const [path,base] of Object.entries(bases))assert.equal(digest(await readFile(join(root,path))),base,path);
 const active=await readdir(join(root,".cache/f/runs"));
 for(const id of active.filter(id=>id>=runId)) {
  const record=await readFile(join(root,".cache/f/runs",id,"run.json"),"utf8").then(JSON.parse,error=>{
   if(error.code==="ENOENT")return null;
   throw error;
  });
  assert(!(record?.state==="running"&&/^repo stage lock .*\/🗑️generated\/lz$/u.test(record.command)),"A Jack stage lock is already running");
 }
}
if(mode==="--inspect") {
 console.log(JSON.stringify({runId,state:await state(),resvg:await registryReady()}));
} else {
 const hold=preparePersistentPhysicalLockV1(join(generated,"jack-registry-dispatch.l"));
 const controller=new AbortController(),interrupt=()=>controller.abort();
 process.once("SIGINT",interrupt);
 process.once("SIGTERM",interrupt);
 try{
  assert(hold.tryLock("exclusive"),"A Jack registry dispatcher already owns the retry");
  console.log("Waiting for the managed Cargo registry refresh and an exact stage preimage.");
  while(await state()==="running")await delay(20000,undefined,{signal:controller.signal});
  assert(await registryReady(),"Managed Cargo registry still has no resvg entry");
  await verifyStage();
  hold.verify();
  controller.signal.throwIfAborted();
  const env={...process.env};
  delete env.SEMIO_RUN_ID;
  delete env.SEMIO_RUN_DIRECTORY;
  const child=Bun.spawn(["repo","stage","lock",relative(root,stage)],{
   cwd:root,env,stdin:"ignore",stdout:"inherit",stderr:"inherit",signal:controller.signal,
  });
  assert.equal(await child.exited,0,"The canonical Jack lock regeneration failed");
 } finally{
  process.removeListener("SIGINT",interrupt);
  process.removeListener("SIGTERM",interrupt);
  hold.close();
 }
}
