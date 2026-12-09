import writableCases from "./🧫️fixtures/💾️writable.json";
import sampleCases from "./🧫️fixtures/📝️sample-bytes.json";
import {commandWriteBytesV1} from "../../../🧵️lane/🧱️component/🟦️.ts";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import componentSchema from "../🧬️schema/🔣️.json";
import {planGcV1,type GcInputV1} from "../../🟦️.ts";
import {nativeImageBackingFilenameV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {createEffectiveMeasureV1,createHonestMeasureV1,headroomWritableBytesV1,headroomSampleBytesV1,headroomImageMountV1} from "../🟦️.ts";

const GIB=1024**3;
const ajv=new Ajv({strict:true});ajv.addSchema(componentSchema,"headroom.json");
const python=(rows:readonly unknown[]):unknown[]=>{const run=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"../🧬️schema/🔣️.json")],{stdin:new TextEncoder().encode(JSON.stringify(rows))});expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);return JSON.parse(new TextDecoder().decode(run.stdout));};
const scratch=():string=>mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"h-"));

test("a demand frees the oldest idle lanes beyond the water marks and never a live lane",()=>{
 const lane=(id:string,bytes:number,lastUsedMs:number,live=false)=>({id,bytes,incrementalBytes:0,lastUsedMs,live}),relaxed={laneIdleMilliseconds:10**9,laneShare:1,incrementalShare:1};
 const input:GcInputV1={capacityBytes:100,volumeBytes:100,freeBytes:60,nowMs:1_000_000,lanes:[lane("p1",10,100_000),lane("p2",10,200_000),lane("p3",10,300_000),lane("live",30,50_000,true),lane("p4",10,900_000)]};
 expect(planGcV1(input,relaxed)).toEqual({removeLanes:[],removeIncremental:[]});
 expect(planGcV1({...input,demandBytes:25},relaxed)).toEqual({removeLanes:["p1","p2","p3"],removeIncremental:[]});
 expect(planGcV1({...input,demandBytes:70},relaxed).removeLanes).toEqual(["p1","p2","p3","p4"]);
 expect(planGcV1({...input,demandBytes:10**6},relaxed).removeLanes).not.toContain("live");
});

test("the gate sees the space an image can really take: a stale volume figure is raised to the container free bytes capped by the host, probed once per window, never above the volume",()=>{
 const root=scratch(),directory=join(root,"b","r"),mount=join(directory,"m"),inside=join(mount,"u");
 try{
  mkdirSync(inside,{recursive:true});writeFileSync(join(directory,nativeImageBackingFilenameV1()),"");
  expect(headroomImageMountV1(inside)).toEqual({mount,directory});expect(headroomImageMountV1(root)).toBeUndefined();
  let clock=0,stale=22.6*GIB,probes=0;const asked:string[]=[],measure=createEffectiveMeasureV1(()=>({volumeBytes:96*GIB,freeBytes:stale}),{now:()=>clock,container:path=>{probes++;asked.push(path);return 60*GIB;},host:path=>{asked.push(path);return 50*GIB;}});
  expect(measure(inside,96*GIB).freeBytes).toBe(50*GIB);expect(asked).toEqual([mount,directory]);
  stale=20*GIB;clock=1000;expect(measure(inside,96*GIB).freeBytes).toBe(47.4*GIB);expect(probes).toBe(1);
  clock=10*60*1000;stale=58*GIB;expect(measure(inside,96*GIB).freeBytes).toBe(58*GIB);expect(probes).toBe(2);
  const huge=createEffectiveMeasureV1(()=>({volumeBytes:96*GIB,freeBytes:1*GIB}),{now:()=>0,container:()=>200*GIB,host:()=>undefined});expect(huge(inside,96*GIB).freeBytes).toBe(96*GIB);
  const honest=createEffectiveMeasureV1(()=>({volumeBytes:96*GIB,freeBytes:30*GIB}),{now:()=>0,container:()=>30.1*GIB,host:()=>50*GIB});expect(honest(inside,96*GIB).freeBytes).toBe(30*GIB);
  const loose=createEffectiveMeasureV1(()=>({volumeBytes:96*GIB,freeBytes:5*GIB}),{now:()=>0,container:()=>{throw Error("no image");},host:()=>1});expect(()=>loose(root,96*GIB)).not.toThrow();expect(loose(root,96*GIB).freeBytes).toBe(5*GIB);
  const blind=createEffectiveMeasureV1(()=>({volumeBytes:96*GIB,freeBytes:96*GIB,unmeasured:true}),{container:()=>1});expect(blind(inside,96*GIB).unmeasured).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the bytes a command can write are the image's own free space, capped by the host only for the growth of a sparse file",()=>{
 expect(ajv.validate({$ref:"headroom.json#/definitions/WritableCases"},writableCases),JSON.stringify(ajv.errors)).toBe(true);
 const oracle=python(writableCases.map(row=>({kind:"writable",input:row.input})));
 writableCases.forEach((row,at)=>{expect(headroomWritableBytesV1(row.input),row.name).toBe(row.expected);expect(oracle[at],row.name).toBe(row.expected);});
});

test("a fixed, preallocated image is measured by its own free space whatever the host has left, a sparse one by the host for its growth",()=>{
 const root=scratch(),image=join(root,"r"),inside=join(image,"m","u");mkdirSync(inside,{recursive:true});writeFileSync(join(image,nativeImageBackingFilenameV1()),"");
 try{
  const base=()=>({volumeBytes:71*GIB,freeBytes:37*GIB}),host=(free:number)=>({host:()=>free});
  expect(headroomImageMountV1(inside),"the fixture is a mounted image").toBeDefined();
  expect(createHonestMeasureV1(base,{...host(10*GIB),allocated:()=>71*GIB})(inside,71*GIB).freeBytes,"fixed").toBe(37*GIB);
  expect(createHonestMeasureV1(base,{...host(23*GIB),allocated:()=>48*GIB})(inside,71*GIB).freeBytes,"sparse with spare blocks").toBe(37*GIB);
  expect(createHonestMeasureV1(base,{...host(10*GIB),allocated:()=>34*GIB})(inside,71*GIB).freeBytes,"sparse, 10 GiB of host for the growth").toBe(10*GIB);
  expect(createHonestMeasureV1(base,{...host(10*GIB),allocated:()=>undefined})(inside,71*GIB).freeBytes,"unknown allocation").toBe(10*GIB);
  expect(createHonestMeasureV1(base,{...host(10*GIB),allocated:()=>71*GIB})(root,71*GIB).freeBytes,"not an image").toBe(37*GIB);
  expect(createHonestMeasureV1(()=>({volumeBytes:71*GIB,freeBytes:71*GIB,unmeasured:true}),host(0))(inside,71*GIB).unmeasured).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a command learns the image growth only while no unmeasured writer can have filled the image",()=>{
 expect(ajv.validate({$ref:"headroom.json#/definitions/SampleCases"},sampleCases),JSON.stringify(ajv.errors)).toBe(true);
 const oracle=python(sampleCases.map(row=>({kind:"sample",input:row.input})));
 sampleCases.forEach((row,at)=>{expect(headroomSampleBytesV1(row.input),row.name).toBe(row.expected);expect(oracle[at],row.name).toBe(row.expected);expect(commandWriteBytesV1(row.input.laneGrownBytes,row.input.usedBeforeBytes,row.input.usedAfterBytes,row.input.exclusive,row.input.wallMs),row.name).toBe(row.expected);});
});
