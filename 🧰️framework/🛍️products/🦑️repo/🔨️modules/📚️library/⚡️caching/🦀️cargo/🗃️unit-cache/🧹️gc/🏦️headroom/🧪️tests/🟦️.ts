import sampleCases from "./🧫️fixtures/📝️sample-bytes.json";
import {commandWriteBytesV1} from "../../../🧵️lane/🧱️component/🟦️.ts";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {join} from "node:path";
import componentSchema from "../🧬️schema/🔣️.json";
import {planGcV1,type GcInputV1} from "../../🟦️.ts";
import {headroomSampleBytesV1} from "../🟦️.ts";

const ajv=new Ajv({strict:true});ajv.addSchema(componentSchema,"headroom.json");
const python=(rows:readonly unknown[]):unknown[]=>{const run=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"../🧬️schema/🔣️.json")],{stdin:new TextEncoder().encode(JSON.stringify(rows))});expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);return JSON.parse(new TextDecoder().decode(run.stdout));};

test("a demand frees the oldest idle lanes beyond the water marks and never a live lane",()=>{
 const lane=(id:string,bytes:number,lastUsedMs:number,live=false)=>({id,bytes,incrementalBytes:0,lastUsedMs,live}),relaxed={laneIdleMilliseconds:10**9,laneShare:1,incrementalShare:1};
 const input:GcInputV1={capacityBytes:100,volumeBytes:100,freeBytes:60,nowMs:1_000_000,lanes:[lane("p1",10,100_000),lane("p2",10,200_000),lane("p3",10,300_000),lane("live",30,50_000,true),lane("p4",10,900_000)]};
 expect(planGcV1(input,relaxed)).toEqual({removeLanes:[],removeIncremental:[]});
 expect(planGcV1({...input,demandBytes:25},relaxed)).toEqual({removeLanes:["p1","p2","p3"],removeIncremental:[]});
 expect(planGcV1({...input,demandBytes:70},relaxed).removeLanes).toEqual(["p1","p2","p3","p4"]);
 expect(planGcV1({...input,demandBytes:10**6},relaxed).removeLanes).not.toContain("live");
});

test("a command learns the image growth only while no unmeasured writer can have filled the image",()=>{
 expect(ajv.validate({$ref:"headroom.json#/definitions/SampleCases"},sampleCases),JSON.stringify(ajv.errors)).toBe(true);
 const oracle=python(sampleCases.map(row=>({kind:"sample",input:row.input})));
 sampleCases.forEach((row,at)=>{expect(headroomSampleBytesV1(row.input),row.name).toBe(row.expected);expect(oracle[at],row.name).toBe(row.expected);expect(commandWriteBytesV1(row.input.laneGrownBytes,row.input.usedBeforeBytes,row.input.usedAfterBytes,row.input.exclusive,row.input.wallMs),row.name).toBe(row.expected);});
});
