import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🚨️handoff.json" with {type:"json"};
import {createDiskWatermarkV1,type DiskWatermarkRunRequestV1} from "../🎛️controller/🟦️.ts";
import {DISK_WATERMARK_POLICY_V1} from "../🟦️.ts";
const G=1024**3,flush=()=>new Promise<void>(done=>setImmediate(done));
test("escalated compaction hands off to hard host reclaim",async()=>{
 const schema={type:"object",required:["version","totalGiB","initialFreeGiB","image","stallMilliseconds","cases"],additionalProperties:false,properties:{version:{const:1},totalGiB:{type:"number"},initialFreeGiB:{type:"number"},image:{type:"object"},stallMilliseconds:{type:"integer"},cases:{type:"array",items:{type:"object",required:["name","afterFreeGiB","leaseBlocked","expected"],additionalProperties:false,properties:{name:{type:"string"},afterFreeGiB:{type:"number"},leaseBlocked:{type:"boolean"},expected:{enum:["host","none"]}}}}}};
 expect(new Ajv().validate(schema,fixture)).toBe(true);const db=new Database(":memory:");try{for(const scenario of fixture.cases){let at=0,free=fixture.initialFreeGiB*G,blocked=false,held=false;const starts:string[]=[],image={id:fixture.image.id,capacityBytes:fixture.image.capacityGiB*G,freeBytes:fixture.image.freeGiB*G,allocatedBytes:fixture.image.allocatedGiB*G};
 const controller=createDiskWatermarkV1({policy:{...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce"},platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:fixture.totalGiB*G,freeBytes:free}),images:()=>[image],override:()=>({source:"default"}),now:()=>at,write:()=>{},publish:()=>{},lease:()=>{if(blocked||held)return undefined;held=true;return()=>{held=false}},run:(request:DiskWatermarkRunRequestV1)=>new Promise((resolve,reject)=>{starts.push(request.scope);request.signal.addEventListener("abort",()=>reject(Error("aborted")),{once:true})})});
 controller.tick("enforce");await flush();expect(starts).toEqual(["compact"]);at=fixture.stallMilliseconds;free=4*G;controller.tick("enforce");await flush();expect(controller.state().counters.escalated).toBe(1);blocked=scenario.leaseBlocked;free=scenario.afterFreeGiB*G;controller.tick("enforce");if(blocked){expect(starts).toEqual(["compact"]);blocked=false;controller.tick("enforce")}await flush();const actual=starts[1]??"none";const oracle=db.query("select case when ?1 < 6 then 'host' else 'none' end").values(scenario.afterFreeGiB)[0]![0];expect(actual).toBe(oracle);expect(actual).toBe(scenario.expected);await controller.stop();}}finally{db.close()}
});
