import {expect, test} from "bun:test";
import {mkdirSync, mkdtempSync, rmSync, symlinkSync, utimesSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../../../../../../🚢️fleet-status/🧬️schema/🔣️.json" with {type:"json"};
import collectionSchema from "../../../../../../🧺️fleet-collect/🧬️schema/🔣️.json" with {type:"json"};
import {collectReadyWorkersV1, type WorkerEnrichmentV1} from "../../🟦️.ts";
import {readFleetWorkersV1} from "../../../../../../🚢️fleet-status/📥️readers/🟦️.ts";

const native=process.env.SEMIO_TEST_FLEET_READER, artifact=process.env.SEMIO_TEST_ARTIFACT_DIR;
const origins=Object.keys(fixture.expected);

function partition(row: Record<string,unknown>) {
 const {hostName,disk,access,mapping,collect}=row;
 return {...hostName===undefined?{}:{hostName},...disk===undefined?{}:{disk},...access===undefined?{}:{access},...mapping===undefined?{}:{mapping},...collect===undefined?{}:{collect}};
}

function writeFixture(store:string, now:number) {
 const write=(origin:string, file:string, value:unknown, age=1000)=>{
  const path=join(store,"v1","origins",origin);
  mkdirSync(path,{recursive:true});writeFileSync(join(path,file),JSON.stringify(value));utimesSync(join(path,file),(now-age)/1000,(now-age)/1000);
 };
 for(const origin of origins)write(origin,"ready.json",{updatedMs:now-120000,state:"ready",ready:true,platform:"linux"});
 write("g1-m01","addresses.json",{hostLabel:"worker"});
 write("g1-server","addresses.json",{hostLabel:"worker-2"});
 write("g1-m02","addresses.json",{hostLabel:"semio-g1-m01"});
 write("g1-m03","addresses.json",{hostLabel:"invalid host"});
 write("g1-m01","access.json",{version:1,originId:"g1-m01",state:"waiting-for-consent"});
 write("g1-m02","access.json",{version:1,originId:"g1-m01",state:"denied"});
 write("g1-m01","partitions.json",{...fixture.disk,atMs:now-120000});
 write("g1-m01","slice-memory.json",fixture.mapping);
 write("g1-m02","slice-memory.json",fixture.mapping,602000);
 const collection=fixture.collection;
 write("g1-m01","collect-last.json",{...collection,result:{...collection.result,startedAtMs:now-130000,updatedAtMs:now-129000,finishedAtMs:now-123000}});
 write("g1-m02","collect-last.json",{...collection,unexpected:true});
 const {finishedAtMs:_,bytes:__,...active}=collection.result;
 write("g1-m03","collect-last.json",{...collection,result:{...active,origin:"g1-m03",state:"running",startedAtMs:now-130000,updatedAtMs:now-129000}});

}

test.skipIf(!native||!artifact)("native worker enrichment preserves origin, freshness and the declared frame shape",async()=>{
 const store=mkdtempSync(join(artifact!,"fe-"));
 const now=fixture.nowMs;
 try {
  writeFixture(store,now);
  const reference=await readFleetWorkersV1({root:store,environment:{SEMIO_FLEET_STORE_ROOT:store},language:"en",now:()=>now});
  expect(Object.fromEntries(reference.workers!.rows.map(row=>[row.origin,partition(row)]))).toEqual(fixture.expected);
  const args=[native!,"--read-fleet","workers",store,String(now),"--details"];
  const child=Bun.spawn(args,{stdout:"pipe",stderr:"pipe"});
  const [lines,error,code]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
  expect([code,error]).toEqual([0,""]);
  const frames=lines.trim().split("\n").map(line=>JSON.parse(line));
  const validator=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/WorkerReadMessage"});
  for(const frame of frames)expect(validator(frame),JSON.stringify(validator.errors)).toBe(true);
  const receiptValidator=new Ajv({strict:false}).compile({definitions:collectionSchema.definitions,$ref:"#/definitions/ResultEnvelope"});
  expect(receiptValidator(fixture.collection)).toBe(true);
  expect(receiptValidator({...fixture.collection,unexpected:true})).toBe(false);
  const details:Record<string,WorkerEnrichmentV1>={};
  expect(await collectReadyWorkersV1({store,nowMs:now,executable:native,origin:"g1-m01",publish:()=>{},
   enrich:(origin,detail)=>{details[origin]={...details[origin],...detail};}})).toHaveLength(3);
  expect<Record<string,unknown>>(details).toEqual({"g1-m01":fixture.expected["g1-m01"]});
  const nativeRows=await readFleetWorkersV1({root:store,environment:{SEMIO_FLEET_STORE_ROOT:store,SEMIO_FLEET_NATIVE_READER:native,SEMIO_FLEET_NATIVE_ENRICHMENT:"2"},language:"en",now:()=>now});
  expect(nativeRows.workers).toEqual(reference.workers);
  const refused=join(store,"v1","origins","g1-m02","collect-last.json");
  const keptItems=Array.from({length:collectionSchema.definitions.ClassRow.properties.keptItems.maxItems},(_,i)=>({path:String(i).padStart(240,"x"),bytes:1,reason:"fixture"}));
  const classes=Array.from({length:collectionSchema.definitions.Result.properties.classes.maxItems},()=>({class:"ticket-output",state:"done",bytes:200,kept:[],items:[],keptItems}));
  const oversized={...fixture.collection,result:{...fixture.collection.result,origin:"g1-m02",classes}};
  expect(receiptValidator(oversized),JSON.stringify(receiptValidator.errors)).toBe(true);
  const bytes=JSON.stringify(oversized);
  expect(Buffer.byteLength(bytes)).toBeGreaterThan(collectionSchema.definitions.Policy.const.maximumRecordBytes);
  writeFileSync(refused,bytes);
  await collectReadyWorkersV1({store,nowMs:now,executable:native,origin:"g1-m02",publish:()=>{},enrich:(_,detail)=>{expect(detail.collect).toBeUndefined();}});
  if(process.platform!=="win32"){
   symlinkSync(join(store,"v1","origins","g1-m01","partitions.json"),join(store,"v1","origins","g1-m03","partitions.json"));
   rmSync(refused);
   symlinkSync(join(store,"v1","origins","g1-m01","collect-last.json"),refused);
   let later:WorkerEnrichmentV1={};
   await collectReadyWorkersV1({store,nowMs:now,executable:native,origin:"g1-m03",publish:()=>{},enrich:(_,detail)=>{later={...later,...detail};}});
   expect<Record<string,unknown>>(later).toEqual(fixture.expected["g1-m03"]);
   await collectReadyWorkersV1({store,nowMs:now,executable:native,origin:"g1-m02",publish:()=>{},enrich:(_,detail)=>{expect(detail.collect).toBeUndefined();}});
  }
  const controller=new AbortController();
  expect(await collectReadyWorkersV1({store,nowMs:now,executable:native,signal:controller.signal,publish:()=>{},enrich:()=>controller.abort()})).toBeUndefined();
 } finally {rmSync(store,{recursive:true,force:true});}
});

const reference=process.env.SEMIO_TEST_FLEET_REFERENCE;
const launcher=process.env.SEMIO_TEST_FLEET_LAUNCHER;
const expectReport=process.env.SEMIO_TEST_FLEET_EXPECT_REPORT==="1";
test.skipIf(!native||!reference||!artifact)("public fleet workers preserves the enriched section in the installed command shape",async()=>{
 const store=mkdtempSync(join(artifact!,"fe-cli-"));
 try {
  writeFixture(store,Date.now());
  const env={...process.env,SEMIO_REPO_PROFILE:"1",SEMIO_FLEET_STORE_ROOT:store,SEMIO_HOST_CAPACITY_DIRECTORY:join(store,"none"),SEMIO_FLEET_ORIGIN:"g1-fixture"};
  const run=async(language:string,flags:string[],useNative:boolean)=>{
   const executable=useNative?launcher??native!:reference!;
   const selectedEnv=useNative&&launcher!==undefined?{...env,SEMIO_FLEET_NATIVE_READER:native,SEMIO_FLEET_NATIVE_ENRICHMENT:"2",SEMIO_FLEET_NATIVE_WORKER_REPORT:expectReport?"1":undefined}:env;
   const begin=performance.now();
   const child=Bun.spawn([executable,"--language="+language,"fleet","status","--section=workers",...flags],{env:selectedEnv,stdout:"pipe",stderr:"pipe"});
   const [stdout,stderr,exit]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
   expect(exit,stderr).toBe(0);
   return {stdout,stderr,milliseconds:performance.now()-begin};
  };
  const withoutClock=(stdout:string)=>{
   const {sections:{workers:{offlineSeconds,counts,rows}},view,version}=JSON.parse(stdout);
   return {view,version,offlineSeconds,counts,rows:rows.map(({recordAgeSeconds,heartbeatAgeSeconds,disk,mapping,collect,...rest}:Record<string,any>)=>({
    ...rest,...disk===undefined?{}:{disk:{...disk,ageSeconds:undefined}},...mapping===undefined?{}:{mapping:{...mapping,ageSeconds:undefined}},...collect===undefined?{}:{collect:{...collect,ageSeconds:undefined}},
   }))};
  };
  for(const [language,flags] of [["en",["--json"]],["de",["--json","--origin=g1-m01"]]] as const){
   const old=await run(language,[...flags],false),current=await run(language,[...flags],true);
   expect(old.stderr).not.toContain("tool.fleet.workers.native-enrichment");
   expect(current.stderr).toContain("tool.fleet.workers.native-enrichment");
   if(expectReport)expect(current.stderr).toContain("tool.fleet.workers.native-report.accepted");
   expect(withoutClock(current.stdout)).toEqual(withoutClock(old.stdout));
   console.log(language,flags.join(" "),Math.round(old.milliseconds),Math.round(current.milliseconds));
  }
  for(const language of ["en","de"]){
   const old=await run(language,["--origin=g1-m03"],false),current=await run(language,["--origin=g1-m03"],true);
   expect(current.stderr).toContain("tool.fleet.workers.native-enrichment");
   if(expectReport)expect(current.stderr).toContain("tool.fleet.workers.native-report.accepted");
   expect(current.stdout).toBe(old.stdout);
  }
 } finally {rmSync(store,{recursive:true,force:true});}
},20_000);
