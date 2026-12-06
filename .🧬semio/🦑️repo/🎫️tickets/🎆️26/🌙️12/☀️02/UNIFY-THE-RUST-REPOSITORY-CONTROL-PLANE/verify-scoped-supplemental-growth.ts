import assert from "node:assert/strict";
import {existsSync,readdirSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {createGrantGrowthPortV1,withRootCommandCapacityV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts";
import {readHostCapacityPolicyV1,type HostSampleV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import buildPolicy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import vectors from "./verify-scoped-supplemental-growth.json" with {type:"json"};

const environment={...process.env},directory=environment.SEMIO_HOST_CAPACITY_DIRECTORY!;
const expected=vectors.find(row=>row.case===process.argv[2]);
assert.ok(expected);
assert.ok(directory);
const grants=()=>existsSync(join(directory,"grants"))?readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json")).map(name=>JSON.parse(readFileSync(join(directory,"grants",name),"utf8"))):[];
const policy=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
const sample=async()=>{
 const host:HostSampleV1={version:1,atMs:Date.now(),platform:process.platform,cores:8,totalMegabytes:16384,availableMegabytes:9000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:100,openFilesMaximum:245760,attachedImages:0};
 return {host,swappedOutMegabytes:0};
};
const diagnostics:string[]=[];
const write=(line:string)=>{diagnostics.push(line);};
const controller=new AbortController();
const result={case:expected.case,starts:false,growthMiB:null as number|null,afterRelease:null as number|null,afterOwner:null as number|null,error:null as string|null};
try{
 await withRootCommandCapacityV1("root:dev hub",async(_initial,pending)=>{
  const admitted=await pending;
  result.starts=true;
  const [parent]=grants();
  assert.ok(parent?.rebuildScope);
  assert.equal(parent.id,admitted.SEMIO_HOST_CAPACITY_GRANT);
  const scope=parent.rebuildScope;
  const child={...environment,...admitted,SEMIO_HOST_CAPACITY_PHASE_MARKS:"off"};
  const port=createGrantGrowthPortV1({environment:child,directory,policy,sample});
  const reply=await port.acquire({unit:"scoped-witness",extraMegabytes:expected.growthMiB,signal:controller.signal,waitMilliseconds:10000,write});
  assert.ok(reply.granted,JSON.stringify(reply));
  try{
   const rows=grants(),growth=rows.find(row=>row.operation==="cargo-growth");
   assert.equal(rows.length,2);
   assert.equal(rows.find(row=>row.id===parent.id)?.rebuildScope,scope);
   assert.equal(typeof rows.find(row=>row.id===parent.id)?.rebuildBookedAtMs,"number");
   assert.equal(growth?.label,"unit-growth:"+parent.id);
   result.growthMiB=growth.reservedMegabytes;
  }finally{reply.release();}
  const deadline=Date.now()+5000;
  while(Date.now()<deadline&&(grants().length!==1||grants()[0]?.rebuildBookedAtMs!==undefined))await delay(10);
  result.afterRelease=grants().length;
  assert.equal(grants()[0]?.rebuildBookedAtMs,undefined);
 },{environment,directory,policy,sample,write,signal:controller.signal,background:true,retainReservation:true});
}catch(error){result.error=String(error);}
result.afterOwner=grants().length;
const {case:_,marked,...want}=expected;
const {case:__,error,...actual}=result;
console.log(JSON.stringify({version:1,marked,...result,diagnostics}));
assert.deepEqual(actual,want);
assert.equal(error,null);
