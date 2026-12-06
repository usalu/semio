/** 🧪️ Replays heavy-command disk admission through the production retained reader and Ajv. */
import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {resolve,join} from "node:path";
import {pathToFileURL} from "node:url";
import {readFile,mkdtemp,writeFile,rm} from "node:fs/promises";
const root=resolve(process.argv[2]!);
const work=resolve(process.argv[3]!);
const moduleRoot=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity");
const load=async(path:string)=>JSON.parse(await readFile(join(moduleRoot,path),"utf8"));
const contract=await load("🧹️disk-watermark/🧬️schema/🔣️.json");
const corpus=await load("💽️disk/🧪️tests/admission.json");
const require=createRequire(resolve(process.argv[4]!,"package.json"));
const Ajv=require("ajv/dist/2020").default;
const validate=new Ajv({strict:false}).compile({...contract.$defs.State,$defs:contract.$defs});
const {awaitDiskWatermarkV1,readDiskWatermarkStateV1,DISK_WATERMARK_POLICY_V1,diskWatermarkTextV1,resolveDiskWatermarksV1,resolveDiskImageMarksV1}=await import(pathToFileURL(join(moduleRoot,"🧹️disk-watermark/🟦️.ts")).href);
const directory=await mkdtemp(join(work,"disk-admission-"));
try {
 for(const {name,state,now,fresh} of corpus.freshness) {
  const path=join(directory,DISK_WATERMARK_POLICY_V1.state.file);
  if(state===null)await rm(path,{force:true}); else await writeFile(path,JSON.stringify(state));
  const isFresh=Boolean(state&&validate(state)&&now-state.atMs<=DISK_WATERMARK_POLICY_V1.state.staleMilliseconds);
  assert.equal(isFresh,fresh,name);
  assert.equal(readDiskWatermarkStateV1(directory,now)!==null,fresh,name);
 }
 const marks={softBytes:200,hardBytes:100,hysteresisBytes:10,targetBytes:210};
 for(const test of corpus.wait)for(const language of ["en","de"] as const) {
  let index=0,now=0;
  const controller=new AbortController();
  const actual:string[]=[];
  const message=(name:string)=>diskWatermarkTextV1(name,language);
  const state=structuredClone(corpus.state);
  if(test.mode==="observe")state.mode="observe";
  if(test.mode==="disabled")state.enabled=false;
  if(test.mode==="cooling"||test.mode==="running")state.gc.state=test.mode;
  assert(validate(state));
  const result=await awaitDiskWatermarkV1({
   facts:()=>test.host[index]===null?undefined:{partition:"host",totalBytes:1000,freeBytes:test.host[index]},
   images:()=>test.image===undefined?[]:[{id:"rust",capacityBytes:1000,freeBytes:test.image[index]}],
   marks:()=>marks,imageMarks:()=>marks,needBytes:0,language,
   state:()=>test.mode==="gone-after-start"&&index>0?null:state, now:()=>now,signal:controller.signal,
   sleep:async (ms:number)=>{
    index++;now+=ms;
    if(test.mode==="aborted-after-start")controller.abort();
    if(test.mode==="deadline-after-start")now+=DISK_WATERMARK_POLICY_V1.admission.maximumWaitMilliseconds;
   },
   report:(line:string)=>{
    const progress=["pending","observing","cooling","starting"].find(key=>line.includes(message("progress."+key)));
    if(progress!==undefined)actual.push(progress==="pending"&&line.includes("image rust")?"image-pending":progress);
    else actual.push(line.includes(message("reason.timeout"))?"timeout":"done");
    assert(!line.includes("{"));
   },
  }).then((result:{outcome:string})=>result.outcome,(error:Error)=>{
   assert.equal(error.name,"AbortError");return"cancelled";
  });
  assert.equal(result,test.expected,test.name);
  assert.deepEqual(actual,test.notices,test.name);
 }
 for(const {platform,total,expected,image,override} of corpus.marks) {
  const resolve=(value?:unknown)=>image?
   resolveDiskImageMarksV1({capacityBytes:total,override:value}):resolveDiskWatermarksV1({platform,totalBytes:total,override:value});
  let actual;
  try { actual=resolve(override); } catch { actual=resolve(); }
  assert.equal(actual.hardBytes,expected,JSON.stringify({platform,total,image,override}));
 }
 console.log(JSON.stringify({retainedFreshness:corpus.freshness.length,ajv:corpus.freshness.length,retainedWait:corpus.wait.length*2,retainedMarks:corpus.marks.length}));
}finally{await rm(directory,{force:true,recursive:true});}
