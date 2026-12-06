import {createGrantGrowthPortV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts";
import {retainCompilerGrowthV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🌱️growth-port/🔒️custody/🟦️.ts";
import assert from "node:assert/strict";
import {existsSync,readdirSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {once} from "node:events";

const mode=process.argv[2]!, directory=process.env.SEMIO_HOST_CAPACITY_DIRECTORY!;
const parent=process.env.SEMIO_HOST_CAPACITY_GRANT;
const rows=(folder:string)=>readdirSync(join(directory,folder)).filter(name=>name.endsWith(".json")).map(name=>JSON.parse(readFileSync(join(directory,folder,name),"utf8")));
async function until<T>(check:()=>T|undefined):Promise<T>{
 const deadline=Date.now()+10000;
 while(Date.now()<deadline){
  const value=check();
  if(value!==undefined)return value;
  await delay(10);
 }
 throw Error("No settlement within ten seconds");
}
const port=createGrantGrowthPortV1();
const report:unknown[]=[], diagnostics:string[]=[];
const ask=(signal:AbortSignal,extraMegabytes=128,floorMegabytes?:number)=>port.acquire({
 unit:"private-growth-proof",extraMegabytes,...floorMegabytes===undefined?{}:{floorMegabytes},signal,waitMilliseconds:10000,write:line=>diagnostics.push(line),
});
if(mode==="queued"){
 const stop=new AbortController(),reply=ask(stop.signal);
 const row=await until(()=>rows("queue").find(row=>row.request.operation==="cargo-growth"));
 assert.ok(row.session);
 stop.abort();
 assert.deepEqual(await reply,{granted:false,reason:"cancelled"});
 assert.equal(rows("queue").length,0);
 assert.equal(rows("grants").length,0);
 report.push({queued:true,withdrawn:true});
}else if(mode==="forged"){
 assert.deepEqual(await ask(new AbortController().signal),{granted:false,reason:"authentication"});
 assert.equal(rows("queue").length,0);
 assert.equal(rows("grants").length,0);
 report.push({forged:true,empty:true});
}else{
 assert.equal(Boolean(parent),mode==="nested");
 const run=async(extra:number,floor?:number,revoke=false)=>{
  const reply=await ask(new AbortController().signal,extra,floor);
  assert.ok(reply.granted);
  const grant=rows("grants").find(row=>row.operation==="cargo-growth");
  assert.ok(grant);
  assert.equal(grant.reservedMegabytes,reply.megabytes);
  assert.equal(grant.label,parent?"unit-growth:"+parent:"unit-growth");
  assert.ok(grant.session);
  assert.notEqual(grant.pid,process.pid);
  if(floor===undefined)assert.equal(reply.megabytes,extra);
  else assert.ok(reply.megabytes!>=floor&&reply.megabytes!<extra);
  const filed=join(directory,"grants",grant.id+".json");
  if(revoke){
   assert.ok(reply.revoked);
   let compilerReaped!:()=>void;
   const terminal=new Promise<void>(resolve=>{compilerReaped=resolve;});
   let reason:unknown;
   const custody=retainCompilerGrowthV1(reply,value=>{reason=value;return terminal;});
   const stopped=once(reply.revoked,"abort");
   process.kill(grant.pid,"SIGINT");
   await stopped;
   assert.equal((reason as Error).cause,"interrupted");
   custody.release();
   await delay(75);
   assert.ok(existsSync(filed));
   compilerReaped();
  }else reply.release();
  await until(()=>existsSync(filed)?undefined:true);
  assert.deepEqual(rows("grants").map(row=>row.id),parent?[parent]:[]);
  report.push({requested:extra,paid:reply.megabytes,session:grant.session,parent:parent??null,revoked:revoke});
 };
 await run(128,undefined,mode==="parentless"&&process.platform!=="win32");
 if(mode==="parentless")await run(65536,64);
}
console.log(JSON.stringify({mode,report,diagnostics}));
